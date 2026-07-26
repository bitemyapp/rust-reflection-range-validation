use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{quote, quote_spanned};
use syn::{Data, DeriveInput, Expr, Fields, parse_macro_input, spanned::Spanned};

/// Generates an inherent `const fn validate(&self) -> bool`.
///
/// Every `#[range(expression)]` expression must evaluate to a value with
/// public `lo` and `hi` fields comparable to the annotated field.
#[proc_macro_derive(RangeValidate, attributes(range))]
pub fn derive_range_validate(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    expand(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand(input: DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return Err(syn::Error::new(
                    name.span(),
                    "RangeValidate requires a struct with named fields",
                ));
            }
        },
        _ => {
            return Err(syn::Error::new(
                name.span(),
                "RangeValidate can only be derived for structs",
            ));
        }
    };

    let mut checks = Vec::new();

    for field in fields {
        let member = field
            .ident
            .as_ref()
            .expect("named fields necessarily have identifiers");

        for annotation in field
            .attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident("range"))
        {
            let range = annotation.parse_args::<Expr>()?;

            checks.push(quote_spanned! { annotation.span() =>
                let range = #range;
                if self.#member < range.lo || self.#member > range.hi {
                    return false;
                }
            });
        }
    }

    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();

    Ok(quote! {
        impl #impl_generics #name #type_generics #where_clause {
            #[must_use]
            pub const fn validate(&self) -> bool {
                #(#checks)*
                true
            }
        }
    })
}
