# `thin_enum_kind` -- Derives kind type of enum

This crate provides `enum HogeKind` for `enum Hoge` and `kind()` function.

```rust
#[thin_enum_kind::derive]
enum Hoge {
    A,
    B {
        field: i32,
    },
    C(String),
}

# Derives
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum HogeKind {
    A,
    B,
    C,
}

# and
impl Hoge {
    #[inline]
    fn kind(&self) -> HogeKind { ... }
}
```

See [docs.rs](https://docs.rs/thin_enum_kind).

# License

This repository is distributed under the terms of both the MIT license and the
Apache License (Version 2.0), with portions covered by various BSD-like
licenses.

See [LICENSE-APACHE](LICENSE-APACHE), [LICENSE-MIT](LICENSE-MIT), and
[COPYRIGHT](COPYRIGHT) for details.
