use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;
#[derive(Debug, Default, Serialize)]
pub struct Graph {
    pub calls: BTreeSet<(String, String)>,
    pub templates: BTreeSet<String>,
}
pub fn from_ast(ast: &Value) -> Graph {
    fn walk(n: &Value, caller: Option<&str>, in_call: bool, g: &mut Graph) {
        let kind = n["kind"].as_str().unwrap_or("");
        let caller = if matches!(kind, "FunctionDecl" | "CXXMethodDecl") {
            n["mangledName"].as_str().or_else(|| n["name"].as_str())
        } else { caller };
        if matches!(kind, "ClassTemplateDecl" | "FunctionTemplateDecl") {
            if let Some(name) = n["name"].as_str() { g.templates.insert(name.into()); }
        }
        if in_call && kind == "DeclRefExpr" && n["referencedDecl"]["kind"] == "FunctionDecl" {
            if let (Some(a), Some(b)) = (caller, n["referencedDecl"]["name"].as_str()) {
                g.calls.insert((a.into(), b.into()));
            }
        }
        if let Some(children) = n["inner"].as_array() {
            for (i,c) in children.iter().enumerate() {
                walk(c, caller, if kind == "CallExpr" { i == 0 } else { in_call }, g);
            }
        }
    }
    let mut g = Graph::default(); walk(ast, None, false, &mut g); g
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn direct_call() {
        let ast = serde_json::json!({"kind":"FunctionDecl","name":"a","inner":[{"kind":"CallExpr","inner":[{"kind":"DeclRefExpr","referencedDecl":{"kind":"FunctionDecl","name":"b"}}]}]});
        assert!(from_ast(&ast).calls.contains(&("a".into(),"b".into())));
    }
}
