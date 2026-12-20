use serde::{Serialize, Deserialize};
use serde_json::Value;
#[derive(Debug, Serialize, Deserialize)]
pub enum Expr { Literal(u32), Param(usize), Binary { op: String, lhs: Box<Expr>, rhs: Box<Expr> } }
#[derive(Debug, Serialize, Deserialize)]
pub struct Function { pub name: String, pub params: usize, pub result: Expr }
pub fn parse(n: &Value) -> Result<Function, String> {
    if n["kind"] != "FunctionDecl" || n["type"]["qualType"].as_str().map_or(true, |s| !s.starts_with("unsigned int (")) || n["variadic"] == true { return Err("unsupported signature".into()); }
    let children = n["inner"].as_array().ok_or("missing body")?;
    let mut ids = Vec::new();
    let mut body = None;
    for c in children {
        match c["kind"].as_str() {
            Some("ParmVarDecl") if c["type"]["qualType"] == "unsigned int" => ids.push(c["id"].as_str().ok_or("missing parameter id")?),
            Some("CompoundStmt") => body = Some(c),
            _ => return Err("unsupported declaration".into()),
        }
    }
    let stmts = body.ok_or("missing body")?["inner"].as_array().ok_or("missing statements")?;
    if stmts.len()!=1 || stmts[0]["kind"]!="ReturnStmt" { return Err("only a single return is supported".into()); }
    fn expr(n: &Value, ids: &[&str]) -> Result<Expr,String> {
        if n["type"]["qualType"] != "unsigned int" { return Err("unsupported expression type".into()); }
        match n["kind"].as_str() {
            Some("IntegerLiteral") => Ok(Expr::Literal(n["value"].as_str().ok_or("missing literal")?.parse().map_err(|_| "invalid literal")?)),
            Some("DeclRefExpr") => Ok(Expr::Param(ids.iter().position(|id| Some(*id)==n["referencedDecl"]["id"].as_str()).ok_or("not a parameter")?)),
            Some("ParenExpr") => expr(&n["inner"][0],ids),
            Some("ImplicitCastExpr") if n["castKind"]=="LValueToRValue" => expr(&n["inner"][0],ids),
            Some("BinaryOperator") => {
                let op=n["opcode"].as_str().ok_or("missing operator")?;
                if !["+","-","*","&","|","^"].contains(&op) { return Err("unsupported operator".into()); }
                Ok(Expr::Binary{op:op.into(),lhs:Box::new(expr(&n["inner"][0],ids)?),rhs:Box::new(expr(&n["inner"][1],ids)?)})
            }
            _ => Err("unsupported expression".into()),
        }
    }
    Ok(Function{name:n["name"].as_str().ok_or("missing name")?.into(),params:ids.len(),result:expr(&stmts[0]["inner"][0],&ids)?})
}
