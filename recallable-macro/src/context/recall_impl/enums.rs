use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::GenericParam;

use crate::context::internal::enums::{
    EnumIr, VariantIr, VariantShape, build_binding_ident, collect_recall_like_bounds_for_enum,
};
use crate::context::internal::shared::{CodegenEnv, CodegenItemIr, FieldIr, FieldStrategy};

/// Prefix of the local alias for `<Enum<..> as Recallable>::Memento`.
///
/// The `Recall` derive expands in its own `const _` block, so the generated memento's
/// concrete name is not in scope there. Qualified paths cannot be used directly in
/// patterns, and `Self::Memento::Variant` is ambiguous when the enum has a variant named
/// `Memento`, so variant patterns go through this alias instead.
///
/// The enum's where clause and bounds are copied into the same block, so the alias would
/// shadow a user type of the same name used there. The enum name is appended to make
/// that collision unlikely; the full name is `__RecallableMementoOf<Enum>`.
const MEMENTO_ALIAS_PREFIX: &str = "__RecallableMementoOf";

#[must_use]
pub(crate) fn gen_enum_recall_impl(ir: &EnumIr, env: &CodegenEnv) -> TokenStream2 {
    let recall_trait = &env.recall_trait;
    let recallable_trait = &env.recallable_trait;
    let impl_generics = ir.impl_generics();
    let enum_type = ir.enum_type();
    let where_clause =
        ir.extend_where_clause(collect_recall_like_bounds_for_enum(ir, env, recall_trait));
    let memento_alias = quote::format_ident!("{MEMENTO_ALIAS_PREFIX}{}", ir.name());
    let alias_params = build_alias_params(ir);
    let (_, type_generics, _) = ir.generics().split_for_impl();
    let alias_path = {
        let turbofish = type_generics.as_turbofish();
        quote! { #memento_alias #turbofish }
    };
    let arms = ir.variants().map(|variant| {
        let variant_name = variant.name;
        let pattern = build_variant_memento_pattern(variant);
        let expr = build_variant_restore_expr(variant, ir.name());
        quote! { #alias_path::#variant_name #pattern => #expr }
    });
    let marker_arm = ir.synthetic_marker_type().map(|_| {
        quote! { #alias_path::__RecallableMarker(_) => unreachable!("marker variant is never constructed"), }
    });

    quote! {
        #[allow(non_camel_case_types)]
        type #memento_alias #alias_params = <#enum_type as #recallable_trait>::Memento;

        #[automatically_derived]
        impl #impl_generics #recall_trait
            for #enum_type
        #where_clause {
            #[inline]
            // For an enum without variants the `match` has type `!`, and rustc before 1.96
            // reports the assignment as unreachable.
            #[allow(unreachable_code)]
            fn recall(&mut self, memento: <Self as #recallable_trait>::Memento) {
                *self = match memento {
                    #(#arms,)*
                    #marker_arm
                };
            }
        }
    }
}

/// Generic parameters for the alias declaration, without bounds or defaults.
fn build_alias_params(ir: &EnumIr) -> Option<TokenStream2> {
    let params = &ir.generics().params;
    if params.is_empty() {
        return None;
    }

    let params = params.iter().map(|param| match param {
        GenericParam::Lifetime(param) => {
            let lifetime = &param.lifetime;
            quote! { #lifetime }
        }
        GenericParam::Type(param) => {
            let ident = &param.ident;
            quote! { #ident }
        }
        GenericParam::Const(param) => {
            let ident = &param.ident;
            let ty = &param.ty;
            quote! { const #ident: #ty }
        }
    });

    Some(quote! { <#(#params),*> })
}

fn build_variant_memento_pattern(variant: &VariantIr<'_>) -> Option<TokenStream2> {
    let mut bindings = variant.kept_bindings().peekable();
    let non_empty = bindings.peek().is_some();
    match variant.shape {
        VariantShape::Named if non_empty => Some(quote! { { #(#bindings),* } }),
        VariantShape::Unnamed if non_empty => Some(quote! { ( #(#bindings),* ) }),
        _ => None,
    }
}

fn build_variant_restore_expr(variant: &VariantIr<'_>, enum_name: &syn::Ident) -> TokenStream2 {
    let variant_name = variant.name;

    match variant.shape {
        VariantShape::Named => {
            let inits = variant.indexed_fields().map(|(index, field)| {
                let member = &field.member;
                if field.strategy == FieldStrategy::StoreAsSelf {
                    quote! { #member }
                } else {
                    let value = build_variant_restore_value(field, index);
                    quote! { #member: #value }
                }
            });
            quote! { #enum_name::#variant_name { #(#inits),* } }
        }
        VariantShape::Unnamed => {
            let values = variant
                .indexed_fields()
                .map(|(index, field)| build_variant_restore_value(field, index));
            quote! { #enum_name::#variant_name(#(#values),*) }
        }
        VariantShape::Unit => quote! { #enum_name::#variant_name },
    }
}

fn build_variant_restore_value(field: &FieldIr<'_>, index: usize) -> TokenStream2 {
    match field.strategy {
        FieldStrategy::StoreAsSelf => {
            let binding = build_binding_ident(field, index);
            quote! { #binding }
        }
        // `analyze_recall_input` only accepts enums whose skipped fields are standard markers.
        FieldStrategy::Skip => quote! { ::core::marker::PhantomData },
        FieldStrategy::StoreAsMemento => unreachable!("nested enum fields require manual recall"),
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;
    use syn::parse_quote;

    use super::gen_enum_recall_impl;
    use crate::context::internal::enums::EnumIr;
    use crate::context::internal::shared::CodegenEnv;

    fn env() -> CodegenEnv {
        CodegenEnv {
            recallable_trait: quote!(::recallable::Recallable),
            recall_trait: quote!(::recallable::Recall),
        }
    }

    #[test]
    fn recall_impl_matches_through_local_alias() {
        let input: syn::DeriveInput = parse_quote! {
            enum Example<'a, T: Clone + 'a, const N: usize = 2>
            where
                T: Default,
            {
                Value(T),
                Bytes { bytes: [u8; N] },
                #[allow(dead_code)]
                Marker(#[recallable(skip)] ::core::marker::PhantomData<&'a T>),
            }
        };
        let ir = EnumIr::analyze(&input).unwrap();

        let tokens = gen_enum_recall_impl(&ir, &env()).to_string();

        assert!(tokens.contains(
            "type __RecallableMementoOfExample < 'a , T , const N : usize > = < Example < 'a , T , N > as :: recallable :: Recallable > :: Memento ;"
        ));
        assert!(tokens.contains(
            "__RecallableMementoOfExample :: < 'a , T , N > :: Value (__recallable_field_0) => Example :: Value (__recallable_field_0)"
        ));
        assert!(tokens.contains(
            "__RecallableMementoOfExample :: < 'a , T , N > :: Marker => Example :: Marker (:: core :: marker :: PhantomData)"
        ));
        assert!(!tokens.contains("__recallable_restore_from_memento"));
        assert!(tokens.contains(
            "# [automatically_derived] impl < 'a , T : Clone + 'a , const N : usize > :: recallable :: Recall"
        ));
    }

    #[test]
    fn recall_impl_without_generics_uses_bare_alias() {
        let input: syn::DeriveInput = parse_quote! {
            enum Example {
                Memento(u32),
                Idle,
            }
        };
        let ir = EnumIr::analyze(&input).unwrap();

        let tokens = gen_enum_recall_impl(&ir, &env()).to_string();

        assert!(tokens.contains(
            "type __RecallableMementoOfExample = < Example as :: recallable :: Recallable > :: Memento ;"
        ));
        assert!(tokens.contains("__RecallableMementoOfExample :: Memento (__recallable_field_0)"));
        assert!(tokens.contains("memento : < Self as :: recallable :: Recallable > :: Memento"));
    }
}
