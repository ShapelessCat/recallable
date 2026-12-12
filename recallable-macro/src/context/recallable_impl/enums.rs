use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::WherePredicate;

use crate::context::internal::enums::{EnumIr, collect_recall_like_bounds_for_enum};
use crate::context::internal::shared::{CodegenEnv, CodegenItemIr};

#[must_use]
pub(crate) fn gen_enum_recallable_impl(ir: &EnumIr, env: &CodegenEnv) -> TokenStream2 {
    let impl_generics = ir.impl_generics();
    let recallable_trait = &env.recallable_trait;
    let enum_type = ir.enum_type();
    let where_clause = build_enum_recallable_where_clause(ir, env);
    let memento_type = ir.memento_type();

    quote! {
        #[automatically_derived]
        impl #impl_generics #recallable_trait
            for #enum_type
        #where_clause {
            type Memento = #memento_type;
        }
    }
}

fn build_enum_recallable_where_clause(ir: &EnumIr, env: &CodegenEnv) -> Option<syn::WhereClause> {
    let extra_bounds = collect_enum_recallable_bounds(ir, env);
    ir.extend_where_clause(extra_bounds)
}

fn collect_enum_recallable_bounds(ir: &EnumIr, env: &CodegenEnv) -> Vec<WherePredicate> {
    collect_recall_like_bounds_for_enum(ir, env, &env.recallable_trait)
}

#[cfg(test)]
mod tests {
    use quote::quote;
    use syn::parse_quote;

    use super::gen_enum_recallable_impl;
    use crate::context::internal::enums::EnumIr;
    use crate::context::internal::shared::CodegenEnv;

    #[test]
    fn recallable_impl_adds_no_inherent_methods() {
        let input: syn::DeriveInput = parse_quote! {
            enum Example {
                Value(u32),
            }
        };
        let ir = EnumIr::analyze(&input).unwrap();
        let env = CodegenEnv {
            recallable_trait: quote!(::recallable::Recallable),
            recall_trait: quote!(::recallable::Recall),
        };

        let tokens = gen_enum_recallable_impl(&ir, &env).to_string();

        assert!(!tokens.contains("impl Example"));
        assert!(!tokens.contains("fn "));
    }
}
