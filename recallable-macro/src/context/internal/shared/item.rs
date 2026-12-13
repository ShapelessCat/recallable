use syn::DeriveInput;

use crate::context::internal::{enums::EnumIr, structs::StructIr};

use super::util::is_recallable_attr;

#[derive(Debug)]
pub(crate) enum ItemIr<'a> {
    Struct(StructIr<'a>),
    Enum(EnumIr<'a>),
}

/// Item-level options parsed from `#[recallable(...)]` on the struct or enum.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ItemOptions {
    /// `#[recallable(skip_memento_default_derives)]`
    pub(crate) skip_memento_default_derives: bool,
    /// `#[recallable(impl_from)]`
    pub(crate) impl_from: bool,
}

pub(crate) fn parse_item_options(input: &DeriveInput) -> syn::Result<ItemOptions> {
    let mut options = ItemOptions::default();
    for attr in input.attrs.iter().filter(|a| is_recallable_attr(a)) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("skip_memento_default_derives") {
                options.skip_memento_default_derives = true;
                Ok(())
            } else if meta.path.is_ident("impl_from") {
                options.impl_from = true;
                Ok(())
            } else if meta.path.is_ident("skip") {
                Err(meta.error("`skip` is a field-level attribute, not an item-level attribute"))
            } else {
                Err(meta.error("unrecognized `recallable` parameter"))
            }
        })?;
    }
    Ok(options)
}

impl<'a> ItemIr<'a> {
    pub(crate) fn analyze(input: &'a DeriveInput) -> syn::Result<Self> {
        match &input.data {
            syn::Data::Struct(_) => Ok(Self::Struct(StructIr::analyze(input)?)),
            syn::Data::Enum(_) => Ok(Self::Enum(EnumIr::analyze(input)?)),
            _ => Err(syn::Error::new_spanned(
                input,
                "This derive macro can only be applied to structs or enums",
            )),
        }
    }

    /// Whether `#[recallable(impl_from)]` asks for a `From<Item>` impl on the memento.
    pub(crate) const fn impl_from(&self) -> bool {
        match self {
            Self::Struct(ir) => ir.impl_from(),
            Self::Enum(ir) => ir.impl_from(),
        }
    }
}

#[cfg(test)]
mod tests {
    use syn::parse_quote;

    use super::{ItemOptions, parse_item_options};

    #[test]
    fn item_level_unknown_recallable_parameter_is_rejected() {
        let input: syn::DeriveInput = parse_quote! {
            #[recallable(unknown)]
            struct Example {
                value: u32,
            }
        };

        let error = parse_item_options(&input).unwrap_err();

        assert_eq!(error.to_string(), "unrecognized `recallable` parameter");
    }

    #[test]
    fn item_level_skip_parameter_is_rejected() {
        let input: syn::DeriveInput = parse_quote! {
            #[recallable(skip)]
            enum Example {
                Value(u32),
            }
        };

        let error = parse_item_options(&input).unwrap_err();

        assert_eq!(
            error.to_string(),
            "`skip` is a field-level attribute, not an item-level attribute"
        );
    }

    #[test]
    fn item_options_default_to_off() {
        let input: syn::DeriveInput = parse_quote! {
            struct Example {
                value: u32,
            }
        };

        assert_eq!(parse_item_options(&input).unwrap(), ItemOptions::default());
    }

    #[test]
    fn item_options_parse_impl_from_with_other_options() {
        let input: syn::DeriveInput = parse_quote! {
            #[recallable(skip_memento_default_derives, impl_from)]
            struct Example {
                value: u32,
            }
        };

        assert_eq!(
            parse_item_options(&input).unwrap(),
            ItemOptions {
                skip_memento_default_derives: true,
                impl_from: true,
            }
        );
    }

    #[test]
    fn item_options_parse_impl_from_across_attributes() {
        let input: syn::DeriveInput = parse_quote! {
            #[recallable(impl_from)]
            #[recallable(skip_memento_default_derives)]
            enum Example {
                Value(u32),
            }
        };

        let options = parse_item_options(&input).unwrap();

        assert!(options.impl_from);
        assert!(options.skip_memento_default_derives);
    }
}
