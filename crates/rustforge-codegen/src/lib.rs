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

pub fn generate_function(f: &rustforge_ir::functions::Function) -> Result<String,String> {
    use rustforge_ir::functions::Expr;
    if !ident(&f.name) { return Err("invalid function name".into()); }
    fn emit(e:&Expr, count:usize, ty:rustforge_ir::types::ScalarType)->Result<String,String> {
        Ok(match e {
            Expr::Literal(v)=>format!("{v}u32"),
            Expr::Signed(v)=>format!("{v}i32"),
            Expr::Float(v)=> { let x=v.parse::<f64>().map_err(|_| "invalid float")?; if !x.is_finite() { return Err("nonfinite float".into()); } format!("{}{}", x, ty.rust_name()) },
            Expr::Param(i) if *i<count=>format!("p{i}"),
            Expr::Param(_)=>return Err("invalid parameter".into()),
            Expr::Binary{op,lhs,rhs}=>{
                let a=emit(lhs,count,ty)?; let b=emit(rhs,count,ty)?;
                match op.as_str(){
                    "+"|"-"|"*" if ty != rustforge_ir::types::ScalarType::U32 => format!("({a} {op} {b})"),
                    "+"=>format!("({a}).wrapping_add({b})"),
                    "-"=>format!("({a}).wrapping_sub({b})"),
                    "*"=>format!("({a}).wrapping_mul({b})"),
                    "&"|"|"|"^"=>format!("({a} {op} {b})"),
                    _=>return Err("invalid operator".into()),
                }
            }
        })
    }
    let args=(0..f.params).map(|i|format!("mut p{i}: {}", f.ty.rust_name())).collect::<Vec<_>>().join(", ");
    use rustforge_ir::functions::Stmt;
    fn statements(stmts:&[Stmt],mut count:usize,ty:rustforge_ir::types::ScalarType, cont:Option<&str>)->Result<String,String>{
    fn condition(c:&rustforge_ir::functions::Condition,count:usize,ty:rustforge_ir::types::ScalarType)->Result<String,String>{
        if !["==","!=","<",">","<=",">="].contains(&c.op.as_str()){return Err("invalid comparison".into());}
        Ok(format!("{} {} {}",emit(&c.lhs,count,ty)?,c.op,emit(&c.rhs,count,ty)?))
    }
    let mut body=String::new();
    for stmt in stmts {
        match stmt {
            Stmt::Let{slot,value} if *slot==count => {
                body.push_str(&format!("let mut p{slot}: {} = {};\n",ty.rust_name(),emit(value,count,ty)?));
                count+=1;
            }
            Stmt::Return(value)=>body.push_str(&format!("return {};\n",emit(value,count,ty)?)),
            Stmt::Assign{slot,value} if *slot<count=>body.push_str(&format!("p{slot} = {};\n",emit(value,count,ty)?)),
            Stmt::Block(inner)=>body.push_str(&format!("{{\n{}}}\n",statements(inner,count,ty,cont)?)),
            Stmt::If{cond,yes,no}=>body.push_str(&format!("if {} {{\n{}}} else {{\n{}}}\n",condition(cond,count,ty)?,statements(yes,count,ty,cont)?,statements(no,count,ty,cont)?)),
            Stmt::While{cond,body:inner}=>body.push_str(&format!("while {} {{\n{}}}\n",condition(cond,count,ty)?,statements(inner,count,ty,Some("continue;"))?)),
            Stmt::DoWhile{cond,body:inner}=>{
                let check=condition(cond,count,ty)?;
                let next=format!("if !({check}) {{ break; }} continue;");
                body.push_str(&format!("loop {{\n{{\n{}}}\nif !({check}) {{ break; }}\n}}\n",statements(inner,count,ty,Some(&next))?));
            }
            Stmt::Break if cont.is_some()=>body.push_str("break;\n"),
            Stmt::Continue if cont.is_some()=>{body.push_str(cont.unwrap());body.push('\n');}
            _=>return Err("invalid local slot".into()),
        }
    }
    Ok(body)
    }
    let body=statements(&f.body,f.params,f.ty,None)?;
    Ok(format!("pub fn r#{}({args}) -> {} {{\n{body}}}",f.name,f.ty.rust_name()))
}
#[cfg(test)]
mod function_tests {
    use super::*;
    use rustforge_ir::functions::{Expr,Function};
    #[test] fn wrapping_add(){
        let f=Function{name:"add".into(),params:1,ty:rustforge_ir::types::ScalarType::U32,body:vec![rustforge_ir::functions::Stmt::Return(Expr::Binary{op:"+".into(),lhs:Box::new(Expr::Param(0)),rhs:Box::new(Expr::Literal(1))})]};
        assert!(generate_function(&f).unwrap().contains("wrapping_add"));
    }
}
