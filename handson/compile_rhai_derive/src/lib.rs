use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, Ident, parse_macro_input};

#[proc_macro_derive(CompileRhai)]
pub fn derive_compile_rhai(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = &input.ident;
    let compiled_struct_name = Ident::new(&format!("Compiled{}", struct_name), struct_name.span());

    let (struct_expanded, impl_expanded) = match input.data {
        Data::Struct(data_struct) => match data_struct.fields {
            Fields::Named(fields_named) => {
                let field_defs = fields_named.named.iter().map(|f| {
                    let field_name = &f.ident;
                    let field_type = &f.ty;
                    quote! {
                        pub #field_name: <#field_type as compile_rhai_core::CompiledRhai>::Compiled
                    }
                });

                let field_conversions = fields_named.named.iter().map(|f| {
                    let field_name = &f.ident;
                    quote! {
                        #field_name: self.#field_name.compile_rhai(engine)?
                    }
                });

                (
                    quote! {
                        #[derive(Debug)]
                        struct #compiled_struct_name {
                            #(#field_defs),*
                        }
                    },
                    quote! {
                        impl compile_rhai_core::CompiledRhai for #struct_name {
                            type Compiled = #compiled_struct_name;
                            type Error = rhai::ParseError;

                            fn compile_rhai(
                                &self,
                                engine: &rhai::Engine,
                            ) -> Result<Self::Compiled, Self::Error> {
                                Ok(#compiled_struct_name {
                                    #(#field_conversions),*
                                })
                            }
                        }
                    },
                )
            }
            Fields::Unnamed(fields_unnamed) => {
                let field_defs = fields_unnamed.unnamed.iter().map(|f| {
                    let field_type = &f.ty;
                    quote! {
                        <#field_type as compile_rhai_core::CompiledRhai>::Compiled
                    }
                });
                let field_conversions =
                    fields_unnamed.unnamed.iter().enumerate().map(|(idx, f)| {
                        let idx = syn::Index::from(idx);
                        quote! {
                            self.#idx.compile_rhai(engine)?
                        }
                    });

                (
                    quote! {
                        #[derive(Debug)]
                        struct #compiled_struct_name (
                            #(#field_defs),*
                        );
                    },
                    quote! {
                        impl compile_rhai_core::CompiledRhai for #struct_name {
                            type Compiled = #compiled_struct_name;
                            type Error = rhai::ParseError;

                            fn compile_rhai(
                                &self,
                                engine: &rhai::Engine,
                            ) -> Result<Self::Compiled, Self::Error> {
                                Ok(#compiled_struct_name (
                                    #(#field_conversions),*
                                ))
                            }
                        }
                    },
                )
            }
            _ => (
                quote! {
                    #[derive(Debug)] struct #compiled_struct_name;
                },
                quote! {
                        impl compile_rhai_core::CompiledRhai for #struct_name {
                            type Compiled = #compiled_struct_name;
                            type Error = rhai::ParseError;

                            fn compile_rhai(
                                &self,
                                engine: &rhai::Engine,
                            ) -> Result<Self::Compiled, Self::Error> {
                                Ok(#compiled_struct_name)
                            }
                        }
                },
            ),
        },
        _ => unimplemented!("Only struct are supported in Step 3."),
    };
    let expanded = quote! {
        #struct_expanded
        #impl_expanded
    };
    TokenStream::from(expanded)
}
