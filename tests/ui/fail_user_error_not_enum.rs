#[thin_enum_kind::derive]
struct NotAnEnum {
    #[allow(dead_code)]
    x: i32,
}

fn main() {}
