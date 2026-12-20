use rustforge_ir::Record;
fn ident(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_') && s != "_" && !["self","Self","super","crate"].contains(&s)
}
pub fn generate_record(r: &Record) -> Result<String, String> {
    if !r.blockers.is_empty() { return Err(r.blockers.join(", ")); }
    if !ident(&r.name) { return Err("unsupported record name".into()); }
    let mut out = format!("#[repr(C)]\npub struct r#{} {{\n", r.name);
    for f in &r.fields {
        if !ident(&f.name) { return Err("unsupported field name".into()); }
        let ty = match f.ty.as_str() {
            "int" => "core::ffi::c_int",
            "unsigned int" => "core::ffi::c_uint",
            "short" => "core::ffi::c_short",
            "unsigned short" => "core::ffi::c_ushort",
            "long" => "core::ffi::c_long",
            "unsigned long" => "core::ffi::c_ulong",
            "char" => "core::ffi::c_char",
            "float" => "f32",
            "double" => "f64",
            _ => return Err(format!("unsupported type: {}", f.ty)),
        };
        out.push_str(&format!("    pub r#{}: {},\n", f.name, ty));
    }
    out.push_str("}\n"); Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    use rustforge_ir::Field;
    #[test] fn scalar_record() {
        let r = Record { name:"Vec2".into(), fields:vec![Field{name:"x".into(),ty:"float".into()}], blockers:vec![] };
        assert!(generate_record(&r).unwrap().contains("f32"));
    }
    #[test] fn rejects_pointer() {
        let r = Record { name:"Node".into(), fields:vec![Field{name:"next".into(),ty:"Node *".into()}], blockers:vec![] };
        assert!(generate_record(&r).is_err());
    }
}
