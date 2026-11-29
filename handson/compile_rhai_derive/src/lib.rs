use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{Data, DeriveInput, Error, Fields, Ident, parse_macro_input};

#[proc_macro_derive(CompileRhai)]
pub fn derive_compile_rhai(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let type_name = &input.ident;
    let compiled_type_name = Ident::new(&format!("Compiled{}", type_name), type_name.span());

    let result = match input.data {
        // === struct ===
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

                Ok((
                    quote! {
                        #[derive(Debug)]
                        struct #compiled_type_name {
                            #(#field_defs),*
                        }
                    },
                    quote! {
                        impl compile_rhai_core::CompiledRhai for #type_name {
                            type Compiled = #compiled_type_name;
                            type Error = rhai::ParseError;

                            fn compile_rhai(
                                &self,
                                engine: &rhai::Engine,
                            ) -> Result<Self::Compiled, Self::Error> {
                                Ok(#compiled_type_name {
                                    #(#field_conversions),*
                                })
                            }
                        }
                    },
                ))
            }
            Fields::Unnamed(fields_unnamed) => {
                let field_defs = fields_unnamed.unnamed.iter().map(|f| {
                    let field_type = &f.ty;
                    quote! {
                        <#field_type as compile_rhai_core::CompiledRhai>::Compiled
                    }
                });
                let field_conversions =
                    fields_unnamed.unnamed.iter().enumerate().map(|(idx, _f)| {
                        let idx = syn::Index::from(idx);
                        quote! {
                            self.#idx.compile_rhai(engine)?
                        }
                    });

                Ok((
                    quote! {
                        #[derive(Debug)]
                        struct #compiled_type_name (
                            #(#field_defs),*
                        );
                    },
                    quote! {
                        impl compile_rhai_core::CompiledRhai for #type_name {
                            type Compiled = #compiled_type_name;
                            type Error = rhai::ParseError;

                            fn compile_rhai(
                                &self,
                                engine: &rhai::Engine,
                            ) -> Result<Self::Compiled, Self::Error> {
                                Ok(#compiled_type_name (
                                    #(#field_conversions),*
                                ))
                            }
                        }
                    },
                ))
            }
            _ => Ok((
                quote! {
                    #[derive(Debug)] struct #compiled_type_name;
                },
                quote! {
                        impl compile_rhai_core::CompiledRhai for #type_name {
                            type Compiled = #compiled_type_name;
                            type Error = rhai::ParseError;

                            fn compile_rhai(
                                &self,
                                engine: &rhai::Engine,
                            ) -> Result<Self::Compiled, Self::Error> {
                                Ok(#compiled_type_name)
                            }
                        }
                },
            )),
        },

        // === enum ===
        Data::Enum(data_enum) => {
            let def_and_arms = data_enum.variants.iter().map(|variant| {
                let vari_ident = &variant.ident;

                match &variant.fields {
                    Fields::Named(_fields) => {
                        unimplemented!("Named fields in enums are not yet supported.")
                    }
                    Fields::Unnamed(fields) => {
                        let field_def = fields.unnamed.iter().map(|f| {
                            let field_type = &f.ty;
                            quote! {
                                <#field_type as compile_rhai_core::CompiledRhai>::Compiled
                            }
                        });
                        let list = fields.unnamed.iter().enumerate().map(|(idx, _f)| {
                            let field_name =
                                syn::Ident::new(&format!("field{}", idx), Span::mixed_site()); // TODO: Check if this span is correct
                            (
                                quote! {
                                    #field_name
                                },
                                quote! {
                                    #field_name.compile_rhai(engine)?
                                },
                            )
                        });
                        let inner_names = list.clone().map(|(name, _)| name);
                        let converted_fields = list.map(|(_, conversion)| conversion);

                        (
                            quote! {
                                #vari_ident(#(#field_def),*)
                            },
                            quote! {
                                #type_name::#vari_ident ( #(#inner_names),* ) => {
                                    Ok(#compiled_type_name::#vari_ident ( #(#converted_fields),* ))
                                }
                            },
                        )
                    }
                    Fields::Unit => (
                        quote! {
                            #vari_ident
                        },
                        quote! {
                            #type_name::#vari_ident => Ok(#compiled_type_name::#vari_ident)
                        },
                    ),
                }
            });
            let defs = def_and_arms.clone().map(|(def, _)| def);
            let arms = def_and_arms.map(|(_, arm)| arm);

            Ok((
                quote! {
                    #[derive(Debug)]
                    enum #compiled_type_name {
                        #(#defs),*
                    }
                },
                quote! {
                    impl compile_rhai_core::CompiledRhai for #type_name {
                        type Compiled = #compiled_type_name;
                        type Error = rhai::ParseError;

                        fn compile_rhai(
                            &self,
                            engine: &rhai::Engine,
                        ) -> Result<Self::Compiled, Self::Error> {
                            match self {
                                #(#arms),*
                            }
                        }
                    }
                },
            ))
        }
        Data::Union(_) => Err(Error::new_spanned(
            input,
            "CompileRhai derive macro does not support union types.",
        )),
    };
    result
        .map(|(compiled_type_expanded, impl_expanded)| {
            let expanded = quote! {
                #compiled_type_expanded
                #impl_expanded
            };
            TokenStream::from(expanded)
        })
        .unwrap_or_else(|err| TokenStream::from(err.to_compile_error()))
}
