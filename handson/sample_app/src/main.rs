use compile_rhai_core::prelude::*;
use compile_rhai_derive::CompileRhai;
use rhai::Engine;
use serde::{Deserialize, Serialize};

fn check_named_field_struct() {
    #[derive(Debug, Clone, Serialize, Deserialize, CompileRhai)]
    struct Play {
        pub speed: Val<f32>,
        pub repeat: Val<bool>,
    }

    let json = r#"
    {
        "speed": { "Rhai": "2.0 + 1.1" },
        "repeat": { "Const": true }
    }
    "#;

    let play: Play = serde_json::from_str(json).expect("Failed to deserialize Play");
    let engine = Engine::new();

    let compiled = play.compile_rhai(&engine).expect("Failed to compile Play");

    println!("Compiled Play: {:?}", compiled);

    if let CompiledVal::Rhai(rhai_script) = compiled.speed {
        let result = engine
            .eval_ast_coerce::<f32>(&rhai_script.ast)
            .expect("Failed to evaluate speed");
        println!("- Evaluated speed: {:?}", result);
    } else {
        panic!("Expected speed to be a Rhai script");
    }
}

fn check_unnamed_field_struct() {
    #[derive(Debug, Clone, Serialize, Deserialize, CompileRhai)]
    struct Play(Val<f32>, Val<bool>);
    let json = r#"
    [
        { "Rhai": "2.0 + 1.1" },
        { "Const": true }
    ]
    "#;

    let play: Play = serde_json::from_str(json).expect("Failed to deserialize Play");
    let engine = Engine::new();
    let compiled = play.compile_rhai(&engine).expect("Failed to compile Play");

    println!("Compiled Play: {:?}", compiled);

    if let CompiledVal::Rhai(rhai_script) = compiled.0 {
        let result = engine
            .eval_ast_coerce::<f32>(&rhai_script.ast)
            .expect("Failed to evaluate speed");
        println!("- Evaluated speed: {:?}", result);
    } else {
        panic!("Expected speed to be a Rhai script");
    }
}

fn check_unit_struct() {
    #[derive(Debug, Clone, Serialize, Deserialize, CompileRhai)]
    struct Play;
    let json = r#"
    null
    "#; // serde represents unit structs as null in JSON

    let play: Play = serde_json::from_str(json).expect("Failed to deserialize Play");
    let engine = Engine::new();
    let compiled = play.compile_rhai(&engine).expect("Failed to compile Play");

    println!("Compiled Play: {:?}", compiled);

    // no fields to evaluate
}

fn check_enum() {
    #[derive(Debug, Clone, Serialize, Deserialize, CompileRhai)]
    enum Cmd {
        Play(Val<f32>, Val<bool>),
        SetWeight {
            target: Val<String>,
            weight: Val<f32>,
        },
        Stop,
    }

    let json_plays = [
        r#"
        {
            "Play": [
                { "Rhai": "2.0 + 1.1" },
                { "Const": true }
            ]
        }
        "#,
        r#"
        {
        "SetWeight": {
            "target": { "Const": "arm" },
            "weight": { "Rhai": "0.5 * 2.0" }
        }
        }
        "#,
    ];

    for json in json_plays {
        let cmd: Cmd = serde_json::from_str(json).expect("Failed to deserialize Cmd");
        let engine = Engine::new();
        let compiled = cmd.compile_rhai(&engine).expect("Failed to compile Play");

        println!("Compiled Cmd::Play: {:?}", compiled);

        if let CompiledCmd::Play(speed, _repeat) = compiled {
            // The following code snippet does not compile due to the following error:
            //
            // ```rust
            // if let <Cmd as compile_rhai_core::CompiledRhai>::Compiled::Play(speed, _repeat) = compiled {
            // ```
            //
            // Error:
            // 1. usage of qualified paths in this context is experimental
            // see issue #86935 <https://github.com/rust-lang/rust/issues/86935> for more information [E0658]
            if let CompiledVal::Rhai(rhai_script) = speed {
                let result = engine
                    .eval_ast_coerce::<f32>(&rhai_script.ast)
                    .expect("Failed to evaluate speed");
                println!("- Evaluated speed: {:?}", result);
            } else {
                panic!("Expected speed to be a Rhai script");
            }
        }
        else if let CompiledCmd::SetWeight { target:_, weight } = compiled {
            if let CompiledVal::Rhai(rhai_script) = weight {
                let result = engine
                    .eval_ast_coerce::<f32>(&rhai_script.ast)
                    .expect("Failed to evaluate weight");
                println!("- Evaluated weight: {:?}", result);
            } else {
                panic!("Expected weight to be a Rhai script");
            }
        } else {
            panic!("Expected Cmd::Play variant");
        }
    }
}

fn main() {
    check_named_field_struct();
    check_unnamed_field_struct();
    check_unit_struct();
    check_enum();
}
