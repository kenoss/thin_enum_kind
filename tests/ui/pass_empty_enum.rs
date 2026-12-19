#[thin_enum_kind::derive]
enum Empty {}

#[allow(dead_code)]
fn check(e: &Empty) -> EmptyKind {
    e.kind()
}

fn main() {}
