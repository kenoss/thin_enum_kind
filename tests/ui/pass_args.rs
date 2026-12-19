#[thin_enum_kind::derive(
    name = CustomKind,
    fn_name = custom_kind,
    attr(derive(PartialOrd, Ord)),
    attr(allow(dead_code)),
)]
enum Hoge {
    A,
    B(i32),
    C {
        #[allow(dead_code)]
        x: i32,
    },
}

fn main() {
    let a = Hoge::A;
    let b = Hoge::B(1);
    let c = Hoge::C { x: 2 };

    assert_eq!(a.custom_kind(), CustomKind::A);
    assert_eq!(b.custom_kind(), CustomKind::B);
    assert_eq!(c.custom_kind(), CustomKind::C);
    assert!(a.custom_kind() < b.custom_kind());
    assert!(b.custom_kind() < c.custom_kind());
    assert_eq!(CustomKind::from(&a), CustomKind::A);
    assert_eq!(CustomKind::from(b), CustomKind::B);
}
