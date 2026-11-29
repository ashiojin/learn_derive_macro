use rhai::{AST, Engine, ParseError};
use serde::{Deserialize, Serialize};

mod from_dynamic;

pub mod prelude {
    pub use crate::from_dynamic::{EvalAstCoerce, FromRhaiDynamic};
    pub use crate::{CompiledRhai, CompiledVal, RhaiScript, Val};
}

/// A value that can either be a Rhai script or a constant value of type `V`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Val<V: Clone> {
    Rhai(String),
    Const(V),
}
impl<V: Clone> Val<V> {
    pub fn constant(value: V) -> Self {
        Val::Const(value)
    }

    pub fn rhai(script: &str) -> Self {
        Val::Rhai(script.to_string())
    }
}

#[derive(Debug, Clone)]
pub struct RhaiScript {
    pub ast: AST,
}

#[derive(Debug, Clone)]
pub enum CompiledVal<V> {
    Rhai(RhaiScript),
    Const(V),
}

pub trait CompiledRhai {
    type Compiled;
    type Error;

    fn compile_rhai(&self, engine: &Engine) -> Result<Self::Compiled, Self::Error>;
}

impl <V: Clone> CompiledRhai for Val<V> {
    type Compiled = CompiledVal<V>;
    type Error = ParseError;

    fn compile_rhai(&self, engine: &Engine) -> Result<Self::Compiled, Self::Error> {
        match self {
            Val::Rhai(script_str) => {
                let ast = engine.compile(script_str)?;
                Ok(CompiledVal::Rhai(RhaiScript{ ast }))
            }
            Val::Const(value) => Ok(CompiledVal::Const(value.clone()))
        }
    }
}
