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
        let ty = rust_type(&f.ty)?;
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

pub fn rust_type(ty: &str) -> Result<String, String> {
    if let Some((base, dims)) = ty.split_once('[') {
        let mut result = rust_type(base.trim())?;
        let mut sizes = Vec::new();
        for dim in dims.split('[') {
            let n = dim.strip_suffix(']').ok_or("invalid array type")?.parse::<usize>().map_err(|_| "nonconstant array size")?;
            if n == 0 { return Err("zero length array".into()); }
            sizes.push(n);
        }
        for n in sizes.into_iter().rev() { result = format!("[{result}; {n}]"); }
        return Ok(result);
    }
    let scalar = match ty {
            "int" => "core::ffi::c_int",
            "unsigned int" => "core::ffi::c_uint",
            "short" => "core::ffi::c_short",
            "unsigned short" => "core::ffi::c_ushort",
            "long" => "core::ffi::c_long",
            "unsigned long" => "core::ffi::c_ulong",
            "char" => "core::ffi::c_char",
            "float" => "f32",
            "double" => "f64",
            "signed char" => "core::ffi::c_schar",
            "unsigned char" => "core::ffi::c_uchar",
            _ => return Err(format!("unsupported type: {ty}")),
        };

    Ok(scalar.into())
}
#[cfg(test)]
mod array_tests {
    use super::*;
    #[test] fn nested_array() { assert_eq!(rust_type("float[2][3]").unwrap(), "[[f32; 3]; 2]"); }
    #[test] fn rejects_variable_array() { assert!(rust_type("int[n]").is_err()); }
}
