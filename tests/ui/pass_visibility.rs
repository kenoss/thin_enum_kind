mod inner {
    #[thin_enum_kind::derive]
    pub enum PubEnum {
        A,
        B(i32),
    }

    #[thin_enum_kind::derive]
    pub(crate) enum CrateEnum {
        X,
        Y {
            #[allow(dead_code)]
            v: u8,
        },
    }

    #[thin_enum_kind::derive]
    enum PrivEnum {
        P,
    }

    pub fn check_priv() {
        let p = PrivEnum::P;
        assert_eq!(p.kind(), PrivEnumKind::P);
    }
}

fn main() {
    let a = inner::PubEnum::A;
    assert_eq!(a.kind(), inner::PubEnumKind::A);

    let b = inner::PubEnum::B(10);
    assert_eq!(b.kind(), inner::PubEnumKind::B);

    let x = inner::CrateEnum::X;
    assert_eq!(x.kind(), inner::CrateEnumKind::X);

    let y = inner::CrateEnum::Y { v: 1 };
    assert_eq!(y.kind(), inner::CrateEnumKind::Y);

    inner::check_priv();
}
