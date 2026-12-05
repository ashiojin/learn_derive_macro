use proc_macro::{Span, TokenStream};
use quote::quote;
use syn::{Data, DataStruct, DeriveInput, Error, Fields, Ident, parse_macro_input};

#[proc_macro_derive(CompileRhai)]
pub fn derive_compile_rhai(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let type_name = &input.ident;
    let compiled_type_name = &format!("Compiled{}", type_name);

    let result = create_type_for(input, Some(compiled_type_name));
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

fn create_type_for(
    input: DeriveInput,
    compiled_type_name: Option<&str>,
) -> Result<(proc_macro2::TokenStream, proc_macro2::TokenStream), Error> {
    let type_name = &input.ident;
    let compiled_type_name = Ident::new(
        compiled_type_name.unwrap_or(&format!("Compiled{}", type_name)),
        type_name.span(),
    );

    match input.data {
        // === struct ===
        Data::Struct(data_struct) => {
            create_type_for_struct(data_struct, type_name, &compiled_type_name)
        }

        // === enum ===
        Data::Enum(data_enum) => {
            create_type_for_enum(data_enum, type_name, &compiled_type_name)
        }
        Data::Union(_) => Err(Error::new_spanned(
            input,
            "CompileRhai derive macro does not support union types.",
        )),
    }
}

fn create_type_for_struct(
    data_struct: DataStruct,
    type_name: &Ident,
    compiled_type_name: &Ident,
) -> Result<(proc_macro2::TokenStream, proc_macro2::TokenStream), Error> {
    match data_struct.fields {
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
            let field_conversions = fields_unnamed.unnamed.iter().enumerate().map(|(idx, _f)| {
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
        Fields::Unit => Ok((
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
    }
}

fn create_type_for_enum(
    data_enum: syn::DataEnum,
    type_name: &Ident,
    compiled_type_name: &Ident,
) -> Result<(proc_macro2::TokenStream, proc_macro2::TokenStream), Error> {
    let def_and_arms = data_enum.variants.iter().map(|variant| {
        let vari_ident = &variant.ident;

        match &variant.fields {
            Fields::Unnamed(fields) => {
                let field_def = fields.unnamed.iter().map(|f| {
                    let field_type = &f.ty;
                    quote! {
                        <#field_type as compile_rhai_core::CompiledRhai>::Compiled
                    }
                });
                let list = fields.unnamed.iter().enumerate().map(|(idx, _f)| {
                    let field_name = syn::Ident::new(&format!("field{}", idx), Span::mixed_site().into()); // TODO: Check if this span is correct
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
                    // ```rust
                    // // e.g.
                    // Play(<T as CompiledRhai>::Compiled, <U as CompiledRhai>::Compiled)
                    // ```
                    quote! {
                        #vari_ident(#(#field_def),*)
                    },
                    // ```rust
                    // // e.g.
                    // Cmd::Play(field0, field1) => Ok(CompiledCmd::Play(field0.compile_rhai(engine)?, field1.compile_rhai(engine)?))
                    // ```
                    quote! {
                        #type_name::#vari_ident ( #(#inner_names),* ) => {
                            Ok(#compiled_type_name::#vari_ident ( #(#converted_fields),* ))
                        }
                    },
                )
            }
            Fields::Named(fields) => {
                let field_defs = fields.named.iter().map(|f| {
                    let field_name = &f.ident;
                    let field_type = &f.ty;
                    quote! {
                        #field_name: <#field_type as compile_rhai_core::CompiledRhai>::Compiled
                    }
                });
                let field_names = fields.named.iter().map(|f| &f.ident);
                let field_conversions = fields.named.iter().map(|f| {
                    let field_name = &f.ident;
                    quote! {
                        #field_name: #field_name.compile_rhai(engine)?
                    }
                });

                (
                    // ```rust
                    // Play {
                    //   speed: <T as CompiledRhai>::Compiled,
                    //   volume: <U as CompiledRhai>::Compiled,
                    // }
                    // ```
                    quote! {
                        #vari_ident {
                            #(#field_defs),*
                        }
                    },
                    // ```rust
                    // Cmd::Play { speed, volume } => Ok(CompiledCmd::Play {
                    //   speed: speed.compile_rhai(engine)?,
                    //   volume: volume.compile_rhai(engine)?,
                    // }
                    // ```
                    quote! {
                        #type_name::#vari_ident { #(#field_names),* } => {
                            Ok(
                                #compiled_type_name::#vari_ident { #(#field_conversions),* }
                            )
                        }
                    }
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
