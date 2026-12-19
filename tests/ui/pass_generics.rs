#[thin_enum_kind::derive]
enum GenericEnum<'a, T, const N: usize>
where
    T: Clone,
{
    Ref(&'a T),
    Arr([T; N]),
    Empty,
}

fn main() {
    let x = 10i32;
    let e1: GenericEnum<'_, i32, 2> = GenericEnum::Ref(&x);
    let e2: GenericEnum<'_, i32, 2> = GenericEnum::Arr([1, 2]);
    let e3: GenericEnum<'_, i32, 2> = GenericEnum::Empty;

    let k1: GenericEnumKind = e1.kind();
    let k2: GenericEnumKind = e2.kind();
    let k3: GenericEnumKind = e3.kind();

    assert_eq!(k1, GenericEnumKind::Ref);
    assert_eq!(k2, GenericEnumKind::Arr);
    assert_eq!(k3, GenericEnumKind::Empty);

    assert_eq!(GenericEnumKind::from(&e1), GenericEnumKind::Ref);
    assert_eq!(GenericEnumKind::from(&e2), GenericEnumKind::Arr);
    assert_eq!(GenericEnumKind::from(&e3), GenericEnumKind::Empty);
    assert_eq!(GenericEnumKind::from(e1), GenericEnumKind::Ref);
    assert_eq!(GenericEnumKind::from(e2), GenericEnumKind::Arr);
    assert_eq!(GenericEnumKind::from(e3), GenericEnumKind::Empty);
}
