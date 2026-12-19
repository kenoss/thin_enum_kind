use syn::parse::Parse;
use syn::punctuated::Punctuated;

mod kw {
    syn::custom_keyword!(name);
    syn::custom_keyword!(fn_name);
    syn::custom_keyword!(attr);
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct DeriveArgs {
    pub name: Option<syn::Ident>,
    pub fn_name: Option<syn::Ident>,
    pub attrs: Vec<syn::Meta>,
}

impl Parse for DeriveArgs {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut this = DeriveArgs::default();

        let args = Punctuated::<ParsableArg, syn::Token![,]>::parse_terminated(input)?;
        for arg in args {
            match arg {
                ParsableArg::Name { name_kw, name, .. } => {
                    if this.name.is_some() {
                        return Err(syn::Error::new_spanned(
                            name_kw,
                            "duplicate `name` argument",
                        ));
                    }
                    this.name = Some(name);
                }
                ParsableArg::FnName {
                    fn_name_kw,
                    fn_name,
                    ..
                } => {
                    if this.fn_name.is_some() {
                        return Err(syn::Error::new_spanned(
                            fn_name_kw,
                            "duplicate `fn_name` argument",
                        ));
                    }
                    this.fn_name = Some(fn_name);
                }
                ParsableArg::Attr { attrs, .. } => {
                    this.attrs.extend(attrs);
                }
            }
        }

        Ok(this)
    }
}

#[derive(Debug)]
enum ParsableArg {
    Name {
        name_kw: kw::name,
        #[allow(unused)]
        eq_token: syn::Token![=],
        name: syn::Ident,
    },
    FnName {
        fn_name_kw: kw::fn_name,
        #[allow(unused)]
        eq_token: syn::Token![=],
        fn_name: syn::Ident,
    },
    Attr {
        #[allow(unused)]
        attr_kw: kw::attr,
        #[allow(unused)]
        paren_token: syn::token::Paren,
        attrs: Punctuated<syn::Meta, syn::Token![,]>,
    },
}

impl Parse for ParsableArg {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let lookahead = input.lookahead1();
        if lookahead.peek(kw::name) {
            Ok(ParsableArg::Name {
                name_kw: input.parse()?,
                eq_token: input.parse()?,
                name: input.parse()?,
            })
        } else if lookahead.peek(kw::fn_name) {
            Ok(ParsableArg::FnName {
                fn_name_kw: input.parse()?,
                eq_token: input.parse()?,
                fn_name: input.parse()?,
            })
        } else if lookahead.peek(kw::attr) {
            let attr_kw = input.parse()?;
            let content;
            let paren_token = syn::parenthesized!(content in input);
            let attrs = Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated(&content)?;
            Ok(ParsableArg::Attr {
                attr_kw,
                paren_token,
                attrs,
            })
        } else {
            Err(input.error("expected `name`, `fn_name`, or `attr`"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;
    use syn::parse_quote;

    #[test]
    fn parsable() {
        let input = quote! {};
        let expected = DeriveArgs::default();
        assert_eq!(syn::parse2::<DeriveArgs>(input).unwrap(), expected);

        let input = quote! { name = CustomKind };
        let expected = DeriveArgs {
            name: Some(parse_quote!(CustomKind)),
            fn_name: None,
            attrs: vec![],
        };
        assert_eq!(syn::parse2::<DeriveArgs>(input).unwrap(), expected);

        let input = quote! { fn_name = custom_kind };
        let expected = DeriveArgs {
            name: None,
            fn_name: Some(parse_quote!(custom_kind)),
            attrs: vec![],
        };
        assert_eq!(syn::parse2::<DeriveArgs>(input).unwrap(), expected);

        let input = quote! {
            name = CustomKind,
            fn_name = custom_kind,
            attr(derive(PartialOrd, Ord), allow(dead_code)),
            attr(non_exhaustive),
        };
        let expected = DeriveArgs {
            name: Some(parse_quote!(CustomKind)),
            fn_name: Some(parse_quote!(custom_kind)),
            attrs: vec![
                parse_quote!(derive(PartialOrd, Ord)),
                parse_quote!(allow(dead_code)),
                parse_quote!(non_exhaustive),
            ],
        };
        assert_eq!(syn::parse2::<DeriveArgs>(input).unwrap(), expected);
    }

    #[test]
    fn invalid_args() {
        assert!(syn::parse2::<DeriveArgs>(quote! { hoge = hoge }).is_err());
        assert!(syn::parse2::<DeriveArgs>(quote! { name = A, name = B }).is_err());
        assert!(syn::parse2::<DeriveArgs>(quote! { fn_name = a, fn_name = b }).is_err());
    }
}
