//! Derives kind type of enum
//!
//! This crate provides an attribute macro `#[thin_enum_kind::derive]` that generates a fieldless
//! "kind" enum (`<Name>Kind`) and a `kind(&self)` method for an enum.
//!
//! ## Example
//!
//! ```
//! #[thin_enum_kind::derive]
//! enum Hoge {
//!     A,
//!     B {
//!         field: i32,
//!     },
//!     C(String),
//! }
//!
//! // Generates:
//! //
//! // #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
//! // enum HogeKind {
//! //     A,
//! //     B,
//! //     C,
//! // }
//! //
//! // impl Hoge {
//! //     #[inline]
//! //     fn kind(&self) -> HogeKind {
//! //         match self {
//! //             Self::A => HogeKind::A,
//! //             Self::B { .. } => HogeKind::B,
//! //             Self::C(..) => HogeKind::C,
//! //         }
//! //     }
//! // }
//! //
//! // impl From<&Hoge> for HogeKind { ... }
//! // impl From<Hoge> for HogeKind { ... }
//!
//! let a = Hoge::A;
//! let b = Hoge::B { field: 42 };
//! let c = Hoge::C("hello".to_string());
//!
//! assert_eq!(a.kind(), HogeKind::A);
//! assert_eq!(b.kind(), HogeKind::B);
//! assert_eq!(c.kind(), HogeKind::C);
//! assert_eq!(HogeKind::from(&a), HogeKind::A);
//! assert_eq!(HogeKind::from(b), HogeKind::B);
//! ```
//!
//! ## Arguments
//!
//! - `name = <Ident>`: Customizes the name of the generated kind enum. Defaults to `<EnumName>Kind`.
//! - `fn_name = <Ident>`: Customizes the name of the generated method. Defaults to `kind`.
//! - `attr(<Meta>, ...)`: Forwards additional attributes to the generated kind enum (can be
//!   specified multiple times).
//!
//! ```
//! #[thin_enum_kind::derive(
//!     name = MyKind,
//!     fn_name = get_kind,
//!     attr(derive(PartialOrd, Ord)),
//! )]
//! enum Hoge {
//!     A,
//!     B(i32),
//! }
//!
//! assert!(Hoge::A.get_kind() < Hoge::B(1).get_kind());
//! ```

mod args;
mod generate;

use crate::args::DeriveArgs;
use proc_macro2::TokenStream;

/// An attribute macro that generates a fieldless kind enum and a `kind(&self)` method.
///
/// See [toplevel documentation](./) for usage and arguments.
#[proc_macro_attribute]
pub fn derive(
    args: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let item: TokenStream = item.into();
    match derive_aux(args.into(), item.clone()) {
        Ok(x) => x.into(),
        Err(e) => TokenStream::from_iter([e.into_compile_error(), item]).into(),
    }
}

fn derive_aux(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let args: DeriveArgs = syn::parse2(args)?;
    let item_enum: syn::ItemEnum = syn::parse2(item.clone()).map_err(|_| {
        syn::Error::new_spanned(
            &item,
            "`#[thin_enum_kind::derive]` can only be applied to an enum",
        )
    })?;
    Ok(generate::generate(args, item_enum))
}
