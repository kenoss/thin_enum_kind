use crate::args::DeriveArgs;
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};

pub(crate) fn generate(args: DeriveArgs, item_enum: syn::ItemEnum) -> TokenStream {
    let vis = &item_enum.vis;
    let enum_ident = &item_enum.ident;
    let kind_ident = args
        .name
        .unwrap_or_else(|| format_ident!("{}Kind", enum_ident));
    let fn_ident = args
        .fn_name
        .unwrap_or_else(|| syn::Ident::new("kind", Span::call_site()));
    let extra_attrs = args.attrs;

    let kind_variants = item_enum.variants.iter().map(|v| {
        let ident = &v.ident;
        let attrs = v
            .attrs
            .iter()
            .filter(|a| a.path().is_ident("cfg") || a.path().is_ident("doc"));
        quote! {
            #(#attrs)*
            #ident,
        }
    });

    let match_body = if item_enum.variants.is_empty() {
        quote! {
            match *self {}
        }
    } else {
        let arms = item_enum.variants.iter().map(|v| {
            let ident = &v.ident;
            let cfg_attrs = v.attrs.iter().filter(|a| a.path().is_ident("cfg"));
            let pattern = match &v.fields {
                syn::Fields::Unit => quote! { Self::#ident },
                syn::Fields::Unnamed(_) => quote! { Self::#ident(..) },
                syn::Fields::Named(_) => quote! { Self::#ident { .. } },
            };
            quote! {
                #(#cfg_attrs)*
                #pattern => #kind_ident::#ident,
            }
        });
        quote! {
            match self {
                #(#arms)*
            }
        }
    };

    let (impl_generics, ty_generics, where_clause) = item_enum.generics.split_for_impl();

    quote! {
        #item_enum

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #(#[#extra_attrs])*
        #vis enum #kind_ident {
            #(#kind_variants)*
        }

        impl #impl_generics #enum_ident #ty_generics #where_clause {
            #[inline]
            #vis fn #fn_ident(&self) -> #kind_ident {
                #match_body
            }
        }

        impl #impl_generics ::core::convert::From<&#enum_ident #ty_generics> for #kind_ident #where_clause {
            #[inline]
            fn from(value: &#enum_ident #ty_generics) -> Self {
                value.#fn_ident()
            }
        }

        impl #impl_generics ::core::convert::From<#enum_ident #ty_generics> for #kind_ident #where_clause {
            #[inline]
            fn from(value: #enum_ident #ty_generics) -> Self {
                value.#fn_ident()
            }
        }
    }
}
