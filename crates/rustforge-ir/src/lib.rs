pub mod types;
pub mod functions;
use serde::{Serialize, Deserialize};
use serde_json::Value;
#[derive(Debug, Serialize, Deserialize)]
pub struct Field { pub name: String, pub ty: String }
#[derive(Debug, Serialize, Deserialize)]
pub struct Record { pub name: String, pub fields: Vec<Field>, pub blockers: Vec<String> }
pub fn records(ast: &Value) -> Vec<Record> {
    fn walk(n: &Value, out: &mut Vec<Record>) {
        let kind = n["kind"].as_str().unwrap_or("");
        if matches!(kind, "RecordDecl" | "CXXRecordDecl") && n["completeDefinition"] == true && n["isImplicit"] != true {
            if let Some(name) = n["name"].as_str() {
                let mut r = Record { name: name.into(), fields: vec![], blockers: vec![] };
                if n["tagUsed"] == "union" { r.blockers.push("union".into()); }
                if n["bases"].as_array().is_some_and(|b| !b.is_empty()) { r.blockers.push("inheritance".into()); }
                if let Some(children) = n["inner"].as_array() {
                    for c in children {
                        match c["kind"].as_str().unwrap_or("") {
                            "FieldDecl" => {
                                if c["isBitfield"] == true { r.blockers.push("bitfield".into()); }
                                if let (Some(name), Some(ty)) = (c["name"].as_str(), c["type"]["qualType"].as_str()) {
                                    r.fields.push(Field { name: name.into(), ty: ty.into() });
                                } else { r.blockers.push("anonymous field".into()); }
                            }
                            "CXXMethodDecl" | "CXXConstructorDecl" | "CXXDestructorDecl" if c["isImplicit"] != true => r.blockers.push("custom method".into()),
                            "PackedAttr" | "AlignedAttr" => r.blockers.push("custom layout".into()),
                            _ => {}
                        }
                    }
                }
                out.push(r);
            }
        }
        if let Some(children) = n["inner"].as_array() { for c in children { walk(c, out); } }
    }
    let mut out = vec![]; walk(ast, &mut out); out
}
