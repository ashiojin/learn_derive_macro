use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(CompileRhai)]
pub fn derive_compile_rhai(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let expanded = quote! {
        impl #name {
            pub fn macro_installed(&self) -> &'static str {
                concat!(stringify!(#name), " has CompileRhai derived!")
            }
        }
    };

    TokenStream::from(expanded)
}
