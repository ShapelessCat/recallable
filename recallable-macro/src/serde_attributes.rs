use quote::ToTokens;
use syn::{
    Attribute, Fields, Meta, Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

const UNSUPPORTED_SERDE_ATTRIBUTE: &str = "Serde attributes are not supported by generated mementos yet. Define the memento manually and implement `Recallable` and `Recall` (or `TryRecall`).";

pub(crate) fn validate_generated_memento_attrs(input: &syn::DeriveInput) -> syn::Result<()> {
    validate_attributes(&input.attrs, None)?;

    match &input.data {
        syn::Data::Struct(data) => validate_fields(&data.fields),
        syn::Data::Enum(data) => {
            for variant in &data.variants {
                validate_attributes(&variant.attrs, None)?;
                validate_fields(&variant.fields)?;
            }
            Ok(())
        }
        syn::Data::Union(_) => Ok(()),
    }
}

fn validate_fields(fields: &Fields) -> syn::Result<()> {
    for field in fields {
        let recallable_skip_conditions = recallable_skip_conditions(&field.attrs)?;
        validate_attributes(&field.attrs, Some(&recallable_skip_conditions))?;
    }

    Ok(())
}

fn validate_attributes(
    attrs: &[Attribute],
    allowed_serde_skip_conditions: Option<&[String]>,
) -> syn::Result<()> {
    for attr in attrs {
        validate_meta(&attr.meta, &[], allowed_serde_skip_conditions)?;
    }

    Ok(())
}

fn validate_meta(
    meta: &Meta,
    conditions: &[String],
    allowed_serde_skip_conditions: Option<&[String]>,
) -> syn::Result<()> {
    if meta.path().is_ident("serde") {
        let condition = condition_key(conditions);
        let is_allowed_skip = allowed_serde_skip_conditions.is_some_and(|allowed| {
            allowed
                .iter()
                .any(|allowed_condition| allowed_condition == &condition)
        });
        if is_allowed_skip && is_serde_skip_only(meta)? {
            return Ok(());
        }

        return Err(syn::Error::new_spanned(meta, UNSUPPORTED_SERDE_ATTRIBUTE));
    }

    if meta.path().is_ident("cfg_attr") {
        let args = parse_cfg_attr(meta)?;
        let mut nested_conditions = conditions.to_vec();
        nested_conditions.push(args.predicate.to_token_stream().to_string());
        for nested_meta in args.attrs {
            validate_meta(
                &nested_meta,
                &nested_conditions,
                allowed_serde_skip_conditions,
            )?;
        }
    }

    Ok(())
}

fn recallable_skip_conditions(attrs: &[Attribute]) -> syn::Result<Vec<String>> {
    let mut conditions = Vec::new();
    for attr in attrs {
        collect_recallable_skip_conditions(&attr.meta, &[], &mut conditions)?;
    }
    Ok(conditions)
}

fn collect_recallable_skip_conditions(
    meta: &Meta,
    conditions: &[String],
    skip_conditions: &mut Vec<String>,
) -> syn::Result<()> {
    if meta.path().is_ident("recallable") && is_recallable_skip(meta)? {
        skip_conditions.push(condition_key(conditions));
    } else if meta.path().is_ident("cfg_attr") {
        let args = parse_cfg_attr(meta)?;
        let mut nested_conditions = conditions.to_vec();
        nested_conditions.push(args.predicate.to_token_stream().to_string());
        for nested_meta in args.attrs {
            collect_recallable_skip_conditions(&nested_meta, &nested_conditions, skip_conditions)?;
        }
    }

    Ok(())
}

fn is_recallable_skip(meta: &Meta) -> syn::Result<bool> {
    let Meta::List(list) = meta else {
        return Ok(false);
    };

    let options = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
    Ok(options
        .iter()
        .any(|option| matches!(option, Meta::Path(path) if path.is_ident("skip"))))
}

fn is_serde_skip_only(meta: &Meta) -> syn::Result<bool> {
    let Meta::List(list) = meta else {
        return Ok(false);
    };

    let options = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
    Ok(options.len() == 1
        && matches!(options.first(), Some(Meta::Path(path)) if path.is_ident("skip")))
}

fn condition_key(conditions: &[String]) -> String {
    conditions.join(" && ")
}

struct CfgAttrArgs {
    predicate: Meta,
    attrs: Punctuated<Meta, Token![,]>,
}

impl Parse for CfgAttrArgs {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let predicate = input.parse()?;
        let _: Token![,] = input.parse()?;
        let attrs = Punctuated::parse_terminated(input)?;
        Ok(Self { predicate, attrs })
    }
}

fn parse_cfg_attr(meta: &Meta) -> syn::Result<CfgAttrArgs> {
    match meta {
        Meta::List(list) => list.parse_args(),
        _ => Err(syn::Error::new_spanned(
            meta,
            "malformed `cfg_attr` attribute",
        )),
    }
}

#[cfg(test)]
mod tests {
    use syn::parse_quote;

    use super::validate_generated_memento_attrs;

    #[test]
    fn rejects_container_serde_attributes() {
        let input: syn::DeriveInput = parse_quote! {
            #[serde(rename_all = "camelCase")]
            struct Example {
                value: u8,
            }
        };

        let error = validate_generated_memento_attrs(&input).unwrap_err();

        assert!(error.to_string().contains("Serde attributes"));
        assert!(
            error
                .to_string()
                .contains("implement `Recallable` and `Recall`")
        );
    }

    #[test]
    fn rejects_variant_serde_attributes() {
        let input: syn::DeriveInput = parse_quote! {
            enum Example {
                #[serde(alias = "old")]
                Current,
            }
        };

        let error = validate_generated_memento_attrs(&input).unwrap_err();

        assert!(error.to_string().contains("Serde attributes"));
    }

    #[test]
    fn rejects_field_serde_attributes() {
        let input: syn::DeriveInput = parse_quote! {
            struct Example {
                #[serde(rename = "wire")]
                value: u8,
            }
        };

        let error = validate_generated_memento_attrs(&input).unwrap_err();

        assert!(error.to_string().contains("Serde attributes"));
    }

    #[test]
    fn rejects_serde_attributes_nested_in_cfg_attr() {
        let input: syn::DeriveInput = parse_quote! {
            struct Example {
                #[cfg_attr(feature = "legacy", serde(alias = "old"))]
                value: u8,
            }
        };

        let error = validate_generated_memento_attrs(&input).unwrap_err();

        assert!(error.to_string().contains("Serde attributes"));
    }

    #[test]
    fn allows_serde_skip_on_a_recallable_skipped_field() {
        let input: syn::DeriveInput = parse_quote! {
            struct Example {
                #[recallable(skip)]
                #[serde(skip)]
                marker: u8,
            }
        };

        validate_generated_memento_attrs(&input).unwrap();
    }

    #[test]
    fn allows_matching_conditional_serde_and_recallable_skip_attributes() {
        let input: syn::DeriveInput = parse_quote! {
            struct Example {
                #[cfg_attr(feature = "markers", recallable(skip))]
                #[cfg_attr(feature = "markers", serde(skip))]
                marker: u8,
            }
        };

        validate_generated_memento_attrs(&input).unwrap();
    }

    #[test]
    fn rejects_conditional_serde_skip_when_the_recallable_skip_condition_differs() {
        let input: syn::DeriveInput = parse_quote! {
            struct Example {
                #[cfg_attr(feature = "markers", recallable(skip))]
                #[cfg_attr(feature = "serde-shape", serde(skip))]
                marker: u8,
            }
        };

        let error = validate_generated_memento_attrs(&input).unwrap_err();

        assert!(error.to_string().contains("Serde attributes"));
    }

    #[test]
    fn rejects_serde_skip_on_a_retained_field() {
        let input: syn::DeriveInput = parse_quote! {
            struct Example {
                #[serde(skip)]
                value: u8,
            }
        };

        let error = validate_generated_memento_attrs(&input).unwrap_err();

        assert!(error.to_string().contains("Serde attributes"));
    }
}
