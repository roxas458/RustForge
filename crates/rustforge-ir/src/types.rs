use serde::{Serialize, Deserialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScalarType { I32, U32, F32, F64 }
impl ScalarType {
    pub fn from_clang(s: &str) -> Result<Self,String> {
        match s { "int"=>Ok(Self::I32), "unsigned int"=>Ok(Self::U32), "float"=>Ok(Self::F32), "double"=>Ok(Self::F64), _=>Err(format!("unsupported scalar type: {s}")) }
    }
    pub fn rust_name(self)-> &'static str {
        match self { Self::I32=>"i32", Self::U32=>"u32", Self::F32=>"f32", Self::F64=>"f64" }
    }
    pub fn supports(self, op:&str)->bool {
        match self {
            Self::I32|Self::U32=>matches!(op,"+"|"-"|"*"|"&"|"|"|"^"),
            Self::F32|Self::F64=>matches!(op,"+"|"-"|"*"),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn scalar_mapping(){ assert_eq!(ScalarType::from_clang("double").unwrap().rust_name(),"f64"); assert!(ScalarType::from_clang("int *").is_err()); }
    #[test] fn float_rejects_bitwise(){ assert!(!ScalarType::F32.supports("&")); }
}
