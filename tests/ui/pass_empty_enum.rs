#[thin_enum_kind::derive]
enum Empty {}

#[allow(dead_code)]
fn check(e: &Empty) -> EmptyKind {
    e.kind()
}

#[allow(dead_code)]
fn check_from_ref(e: &Empty) -> EmptyKind {
    EmptyKind::from(e)
}

#[allow(dead_code)]
fn check_from(e: Empty) -> EmptyKind {
    EmptyKind::from(e)
}

fn main() {}
