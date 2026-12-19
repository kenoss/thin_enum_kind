#[thin_enum_kind::derive]
#[repr(u8)]
enum WithAttrs {
    /// Doc for A.
    A = 1,
    #[cfg(any())]
    Disabled(i32) = 2,
    #[cfg(all())]
    Enabled {
        #[allow(dead_code)]
        x: i32,
    } = 3,
}

fn main() {
    let a = WithAttrs::A;
    let e = WithAttrs::Enabled { x: 1 };

    assert_eq!(a.kind(), WithAttrsKind::A);
    assert_eq!(e.kind(), WithAttrsKind::Enabled);
}
