use std::collections::HashSet;

#[thin_enum_kind::derive]
enum Hoge {
    A,
    B {
        #[allow(dead_code)]
        x: i32,
        #[allow(dead_code)]
        y: String,
    },
    C(#[allow(dead_code)] usize, #[allow(dead_code)] char),
}

fn main() {
    let a = Hoge::A;
    let b = Hoge::B {
        x: 1,
        y: "hello".to_string(),
    };
    let c = Hoge::C(42, 'z');

    assert_eq!(a.kind(), HogeKind::A);
    assert_eq!(b.kind(), HogeKind::B);
    assert_eq!(c.kind(), HogeKind::C);

    // Copy + Clone + Debug + Eq + Hash
    let k = a.kind();
    let k_copy = k;
    let k_clone = k.clone();
    assert_eq!(k, k_copy);
    assert_eq!(k, k_clone);
    assert_eq!(format!("{k:?}"), "A");

    let mut set = HashSet::new();
    set.insert(a.kind());
    set.insert(b.kind());
    set.insert(c.kind());
    assert_eq!(set.len(), 3);

    // From<&Hoge> and From<Hoge>
    assert_eq!(HogeKind::from(&a), HogeKind::A);
    assert_eq!(HogeKind::from(&b), HogeKind::B);
    assert_eq!(HogeKind::from(&c), HogeKind::C);
    assert_eq!(HogeKind::from(a), HogeKind::A);
    assert_eq!(HogeKind::from(b), HogeKind::B);
    let k_into: HogeKind = c.into();
    assert_eq!(k_into, HogeKind::C);
}
