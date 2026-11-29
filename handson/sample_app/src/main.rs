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

fn main() {
    check_named_field_struct();
    check_unnamed_field_struct();
    check_unit_struct();
}
