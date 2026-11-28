use compile_rhai_core::prelude::*;
use compile_rhai_derive::CompileRhai;
use rhai::{Dynamic, Engine, FLOAT};
use serde::{Deserialize, Serialize};

fn check_derive_macro() {
    #[derive(CompileRhai)]
    struct FooBar {
        _field1: bool,
        _field2: f32,
        _field3: String,
    }
    let foobar = FooBar {
        _field1: true,
        _field2: 3.0,
        _field3: "Hello".to_string(),
    };
    println!("Yes! {}", foobar.macro_installed());
}

fn check_core() {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    struct Play {
        pub speed: Val<f32>,
        pub repeat: Val<bool>,
    }

    #[derive(Debug, Clone)]
    struct CompiledPlayByHand {
        pub speed: CompiledVal<f32>,
        pub repeat: CompiledVal<bool>,
    }

    impl CompiledRhai for Play {
        type Compiled = CompiledPlayByHand;
        type Error = rhai::ParseError;

        fn comiple_rhai(self, engine: &rhai::Engine) -> Result<Self::Compiled, Self::Error> {
            Ok(CompiledPlayByHand {
                speed: self.speed.comiple_rhai(engine)?,
                repeat: self.repeat.comiple_rhai(engine)?,
            })
        }
    }

    let json = r#"
    {
        "speed": { "Rhai": "2.0 + 1.1" },
        "repeat": { "Const": true }
    }
    "#;

    let play: Play = serde_json::from_str(json).expect("Failed to deserialize Play");
    let engine = Engine::new();

    let compiled = play.comiple_rhai(&engine).expect("Failed to compile Play");

    println!("Compiled Play: {:?}", compiled);

    if let CompiledVal::Rhai(rhai_script) = compiled.speed {
        // let result = engine.eval_ast::<Dynamic>(&rhai_script.ast).expect("Failed to evaluate speed");
        // let result = result.try_cast_result::<FLOAT>();
        // let result: f32 = result.expect("Failed to cast result to f32") as f32;
        let result = engine.eval_ast_coerce::<f32>(&rhai_script.ast).expect("Failed to evaluate speed");
        println!("- Evaluated speed: {:?}", result);
    } else {
        panic!("Expected speed to be a Rhai script");
    }
}

fn main() {
    check_derive_macro();
    check_core();
}
