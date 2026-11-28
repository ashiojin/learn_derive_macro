## TODO

### Add `eval()` to `CompiledVal` and `CompiledXxx`

### Issue: `CompiledRhai` Is Not Suitable Name

### Issus: Type of Return Value Will Be System Type

```rust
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

    let json = r#"
    {
        "speed": { "Rhai": "2.0 + 1.1" },
        "repeat": { "Const": true }
    }
    "#;
    if let CompiledVal::Rhai(rhai_script) = compiled.speed {
        let result = engine.eval_ast::<f32>(&rhai_script.ast).expect("Failed to evaluate speed"); // FIXME: PANIC!: ErrorMismatchOutputType("f32", "f64", none)
        // * `FLOAT` is f64
        println!("- Evaluated speed: {:?}", result);
    }
```

Gemini くんの解答: `Dynamic` で受けて、システムが許容する変換ルールを適用する ※プロンプトでは AST ではなくスクリプトを直接 `eval()` する形式にて相談した。AST変換を行うパターンでも問題点は同じ
```txt
use rhai::{Dynamic, Engine, EvalAltResult, FLOAT};

trait FromRhaiDynamic: Sized {
    fn from_dynamic(val: Dynamic) -> Result<Self, Box<EvalAltResult>>;
}

// f32 の場合は rhai::FLOAT (f64) を優先的に受け取り、f32 に変換する
impl FromRhaiDynamic for f32 {
    fn from_dynamic(val: Dynamic) -> Result<Self, Box<EvalAltResult>> {
        if let Ok(f) = val.clone().cast::<FLOAT>() {
            return Ok(f as f32);
        }
        // もし整数リテラル（例: "3 + 1"）が返ったケースも許容したい場合:
        if let Ok(i) = val.clone().cast::<i64>() {
            return Ok(i as f32);
        }
        // すでに f32 が登録・返却されている場合
        if let Ok(f32_val) = val.clone().cast::<f32>() {
            return Ok(f32_val);
        }

        Err(format!("expected number convertible to f32, got {}", val.type_name()).into())
    }
}

// 他の型（i64, bool, String, FLOAT など）にも同様に実装
impl FromRhaiDynamic for FLOAT {
    fn from_dynamic(val: Dynamic) -> Result<Self, Box<EvalAltResult>> {
        val.cast::<FLOAT>()
            .map_err(|_| format!("expected FLOAT, got {}", val.type_name()).into())
    }
}

impl FromRhaiDynamic for i64 {
    fn from_dynamic(val: Dynamic) -> Result<Self, Box<EvalAltResult>> {
        val.cast::<i64>()
            .map_err(|_| format!("expected i64, got {}", val.type_name()).into())
    }
}

impl FromRhaiDynamic for bool {
    fn from_dynamic(val: Dynamic) -> Result<Self, Box<EvalAltResult>> {
        val.cast::<bool>()
            .map_err(|_| format!("expected bool, got {}", val.type_name()).into())
    }
}

struct Rhai<T>(String);

impl<T: FromRhaiDynamic> Rhai<T> {
    fn eval(&self, engine: &Engine) -> Result<T, Box<EvalAltResult>> {
        let val: Dynamic = engine.eval(&self.0)?;
        T::from_dynamic(val)
    }
}
```
