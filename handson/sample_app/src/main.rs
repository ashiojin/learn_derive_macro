use compile_rhai_derive::CompileRhai;



#[derive(CompileRhai)]
struct FooBar {
    _field1: bool,
    _field2: f32,
    _field3: String,
}

fn main() {
    let foobar = FooBar {
        _field1: true,
        _field2: 3.0,
        _field3: "Hello".to_string(),
    };


    println!("Yes! {}", foobar.macro_installed());
}
