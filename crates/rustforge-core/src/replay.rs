use crate::CompileEntry;
use serde_json::Value;
use std::{path::Path, process::Command};
/// Only a conservative subset of structured compiler arguments is accepted.
pub fn flags(entry: &CompileEntry) -> Result<Vec<String>, String> {
    let args = entry.arguments.as_ref().ok_or("command strings are not supported; use arguments")?;
    if args.is_empty() { return Err("empty arguments".into()); }
    let mut out = vec![];
    let mut it = args.iter().skip(1);
    while let Some(a) = it.next() {
        if a == "-c" || a == &entry.file { continue; }
        if a == "-o" { it.next().ok_or("missing output path")?; continue; }
        if ["-I","-D","-U","-isystem","-iquote","-std","-x"].contains(&a.as_str()) {
            let v = it.next().ok_or("missing flag value")?;
            if v.starts_with('-') || v.starts_with('@') { return Err("invalid flag value".into()); }
            out.extend([a.clone(),v.clone()]);
        } else if ["-I","-D","-U","-std="].iter().any(|p| a.starts_with(p) && a.len()>p.len()) {
            out.push(a.clone());
        } else { return Err(format!("unsupported compiler argument: {a}")); }
    }
    Ok(out)
}
pub fn ast(entry: &CompileEntry) -> Result<Value, Box<dyn std::error::Error>> {
    let file = Path::new(&entry.file);
    let output = Command::new("clang").current_dir(&entry.directory).args(flags(entry)?)
        .args(["-Xclang","-ast-dump=json","-fsyntax-only","--"]).arg(file).output()?;
    if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).into_owned().into()); }
    Ok(serde_json::from_slice(&output.stdout)?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn filters_output() {
        let e = CompileEntry { directory:".".into(),file:"a.c".into(),arguments:Some(["cc","-Iinc","-c","a.c","-o","a.o"].map(String::from).to_vec()),command:None };
        assert_eq!(flags(&e).unwrap(), vec!["-Iinc"]);
    }
}
