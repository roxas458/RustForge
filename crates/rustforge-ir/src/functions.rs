use serde::{Serialize, Deserialize};
use serde_json::Value;
#[derive(Debug, Serialize, Deserialize)]
pub enum Expr { Signed(i32), Float(String), Literal(u32), Param(usize), Binary { op: String, lhs: Box<Expr>, rhs: Box<Expr> } }
#[derive(Debug, Serialize, Deserialize)]
pub struct Function { pub name: String, pub params: usize, pub ty: super::types::ScalarType, pub result: Expr }
pub fn parse(n: &Value) -> Result<Function, String> {
    if n["kind"] != "FunctionDecl" || n["variadic"] == true { return Err("unsupported signature".into()); }
    let signature = n["type"]["qualType"].as_str().ok_or("missing signature")?;
    let (ret, _) = signature.split_once(" (").ok_or("unsupported signature")?;
    let ty = super::types::ScalarType::from_clang(ret)?;
    let children = n["inner"].as_array().ok_or("missing body")?;
    let mut ids = Vec::new();
    let mut body = None;
    for c in children {
        match c["kind"].as_str() {
            Some("ParmVarDecl") if c["type"]["qualType"] == ret => ids.push(c["id"].as_str().ok_or("missing parameter id")?),
            Some("CompoundStmt") => body = Some(c),
            _ => return Err("unsupported declaration".into()),
        }
    }
    let stmts = body.ok_or("missing body")?["inner"].as_array().ok_or("missing statements")?;
    if stmts.len()!=1 || stmts[0]["kind"]!="ReturnStmt" { return Err("only a single return is supported".into()); }
    fn expr(n: &Value, ids: &[&str], ty: super::types::ScalarType) -> Result<Expr,String> {
        if super::types::ScalarType::from_clang(n["type"]["qualType"].as_str().unwrap_or(""))? != ty { return Err("unsupported expression type".into()); }
        match n["kind"].as_str() {
            Some("IntegerLiteral") => {
                let v=n["value"].as_str().ok_or("missing literal")?;
                match ty {
                    super::types::ScalarType::I32=>Ok(Expr::Signed(v.parse().map_err(|_| "invalid signed literal")?)),
                    super::types::ScalarType::U32=>Ok(Expr::Literal(v.parse().map_err(|_| "invalid unsigned literal")?)),
                    _=>Err("unsupported integer literal".into())
                }
            }
            Some("FloatingLiteral") => {
                let v=n["value"].as_str().ok_or("missing literal")?;
                if !v.parse::<f64>().map_or(false, |x| x.is_finite()) { return Err("unsupported floating literal".into()); }
                Ok(Expr::Float(v.into()))
            }
            Some("DeclRefExpr") => Ok(Expr::Param(ids.iter().position(|id| Some(*id)==n["referencedDecl"]["id"].as_str()).ok_or("not a parameter")?)),
            Some("ParenExpr") => expr(&n["inner"][0],ids,ty),
            Some("ImplicitCastExpr") if n["castKind"]=="LValueToRValue" => expr(&n["inner"][0],ids,ty),
            Some("BinaryOperator") => {
                let op=n["opcode"].as_str().ok_or("missing operator")?;
                if !ty.supports(op) { return Err("unsupported operator".into()); }
                Ok(Expr::Binary{op:op.into(),lhs:Box::new(expr(&n["inner"][0],ids,ty)?),rhs:Box::new(expr(&n["inner"][1],ids,ty)?)})
            }
            _ => Err("unsupported expression".into()),
        }
    }
    Ok(Function{name:n["name"].as_str().ok_or("missing name")?.into(),params:ids.len(),ty,result:expr(&stmts[0]["inner"][0],&ids,ty)?})
}
