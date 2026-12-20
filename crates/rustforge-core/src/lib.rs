pub mod graph;
pub mod replay;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{path::Path, process::Command, collections::BTreeSet};

#[derive(Debug, Deserialize)]
pub struct CompileEntry {
    pub directory: String,
    pub file: String,
    pub arguments: Option<Vec<String>>,
    pub command: Option<String>,
}
#[derive(Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Symbol {
    pub kind: String,
    pub name: String,
    pub qualified_type: String,
}
#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub symbols: BTreeSet<Symbol>,
    pub pointer_types: usize,
    pub virtual_methods: usize,
}
pub fn compilation_database(path: &Path) -> Result<Vec<CompileEntry>, Box<dyn std::error::Error>> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}
pub fn analyze_ast(ast: &Value) -> Report {
    fn visit(node: &Value, report: &mut Report) {
        let kind = node["kind"].as_str().unwrap_or("");
        let ty = node["type"]["qualType"].as_str().unwrap_or("");
        if matches!(kind, "FunctionDecl" | "CXXMethodDecl" | "RecordDecl" | "CXXRecordDecl" | "FieldDecl") && node["isImplicit"].as_bool() != Some(true) {
            if let Some(name) = node["name"].as_str() {
                let symbol = Symbol { kind: kind.into(), name: name.into(), qualified_type: ty.into() };
                if report.symbols.insert(symbol) {
                    report.pointer_types += usize::from(ty.contains('*'));
                    report.virtual_methods += usize::from(node["virtual"].as_bool() == Some(true));
                }
            }
        }
        if let Some(children) = node["inner"].as_array() {
            for child in children { visit(child, report); }
        }
    }
    let mut report = Report::default();
    visit(ast, &mut report);
    report
}
pub fn clang_ast(file: &Path, flags: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    let output = Command::new("clang").args(flags).args(["-Xclang", "-ast-dump=json", "-fsyntax-only"]).arg(file).output()?;
    if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).into_owned().into()); }
    Ok(serde_json::from_slice(&output.stdout)?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extracts_symbols() {
        let ast = serde_json::json!({"inner":[{"kind":"CXXMethodDecl","name":"tick","virtual":true,"type":{"qualType":"void ()"}},{"kind":"FieldDecl","name":"data","type":{"qualType":"int *"}}]});
        let report = analyze_ast(&ast);
        assert_eq!(report.symbols.len(), 2);
        assert_eq!(report.pointer_types, 1);
        assert_eq!(report.virtual_methods, 1);
    }
}
