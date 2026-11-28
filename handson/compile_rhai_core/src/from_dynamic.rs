use rhai::{Dynamic, Engine, EvalAltResult};

// TODO: It may be better to sepalate this into a separate crate.

pub trait FromRhaiDynamic: Sized {
    fn from_dynamic(val: Dynamic) -> Result<Self, Box<EvalAltResult>>;
}

pub trait EvalAstCoerce {
    fn eval_ast_coerce<T: FromRhaiDynamic>(&self, ast: &rhai::AST) -> Result<T, Box<EvalAltResult>>;
}

impl EvalAstCoerce for Engine {
    fn eval_ast_coerce<T: FromRhaiDynamic>(&self, ast: &rhai::AST) -> Result<T, Box<EvalAltResult>> {
        let result = self.eval_ast::<Dynamic>(ast)?;
        T::from_dynamic(result)
    }
}

// from_dynamic!(f64 i32 i64 u32 u64 => f32);
macro_rules! from_dynamic {
    ($($from:ty)+ => $to:ty) => {
            impl FromRhaiDynamic for $to {
                fn from_dynamic(val: Dynamic) -> Result<Self, Box<EvalAltResult>> {
                    if let Some(v) = val.clone().try_cast::<$to>() {
                        Ok(v)
                    }
        $(
                    else if let Some(v) = val.clone().try_cast::<$from>() {
                        Ok(v as $to)
                    }
        )+
                    else {
                        Err(format!("Expected number convertible to {}, got {}", stringify!($to), val.type_name()).into())
                    }
                }
            }
    };
}

from_dynamic!(f64 i32 i64 u32 u64 => f32);
from_dynamic!(f32 i32 i64 u32 u64 => f64);

from_dynamic!(i64 u64 u32 => i32);
from_dynamic!(i32 u64 u32 => i64);
