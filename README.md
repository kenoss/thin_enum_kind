# `thin_enum_kind` -- Derives kind type of enum

[<img alt="github" src="https://img.shields.io/badge/github-kenoss/thin_enum_kind-8da0cb?style=for-the-badge&labelColor=555555&logo=github" height="20">](https://github.com/kenoss/thin_enum_kind)
[<img alt="crates.io" src="https://img.shields.io/crates/v/thin_enum_kind.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/thin_enum_kind)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-thin_enum_kind-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">](https://docs.rs/thin_enum_kind)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/kenoss/thin_enum_kind/ci.yaml?branch=main&style=for-the-badge" height="20">](https://github.com/kenoss/thin_enum_kind/actions?query=branch%3Amain)

This crate provides `#[thin_enum_kind::derive]` that generates a fieldless `enum <Name>Kind` and a `kind(&self)` method for an enum.

```rust
#[thin_enum_kind::derive]
enum Hoge {
    A,
    B {
        field: i32,
    },
    C(String),
}

// Generates:
//
// #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
// enum HogeKind {
//     A,
//     B,
//     C,
// }
//
// impl Hoge {
//     #[inline]
//     fn kind(&self) -> HogeKind { ... }
// }
//
// impl From<&Hoge> for HogeKind { ... }
// impl From<Hoge> for HogeKind { ... }
```

See [docs.rs](https://docs.rs/thin_enum_kind).

# License

This repository is distributed under the terms of both the MIT license and the
Apache License (Version 2.0), with portions covered by various BSD-like
licenses.

See [LICENSE-APACHE](LICENSE-APACHE), [LICENSE-MIT](LICENSE-MIT), and
[COPYRIGHT](COPYRIGHT) for details.
