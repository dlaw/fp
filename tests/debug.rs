use fp::*;

#[test]
fn debug_all_types() {
    assert_eq!(format!("{:?}", fp!(I8<8, 4>, -2.5)), "I8<8, 4, false>(-40)");
    assert_eq!(format!("{:?}", fp!(U8<8, 4>, 3.25)), "U8<8, 4>(52)");
    assert_eq!(
        format!("{:?}", fp!(I16<12, 4, true>, -1.75)),
        "I16<12, 4, true>(-28)"
    );
    assert_eq!(format!("{:?}", fp!(U16<12, 4>, 10.5)), "U16<12, 4>(168)");
    assert_eq!(
        format!("{:?}", fp!(I32<16, -2>, -12.0)),
        "I32<16, -2, false>(-3)"
    );
    assert_eq!(format!("{:?}", fp!(U32<16, 8>, 1.5)), "U32<16, 8>(384)");
    assert_eq!(
        format!("{:?}", fp!(I64<32, 0>, -7.0)),
        "I64<32, 0, false>(-7)"
    );
    assert_eq!(format!("{:?}", fp!(U64<32, 0>, 7.0)), "U64<32, 0>(7)");
    assert_eq!(
        format!("{:?}", fp!(I128<64, 1, true>, -0.5)),
        "I128<64, 1, true>(-1)"
    );
    assert_eq!(format!("{:?}", fp!(U128<64, 1>, 0.5)), "U128<64, 1>(1)");
    assert_eq!(
        format!("{:?}", fp!(Isize<16, 4>, -4.5)),
        "Isize<16, 4, false>(-72)"
    );
    assert_eq!(format!("{:?}", fp!(Usize<16, 4>, 4.5)), "Usize<16, 4>(72)");
}

#[test]
fn debug_hex_specifiers() {
    let val = fp!(U8<8, 4>, 1.25); // raw = 20 = 0x14
    assert_eq!(format!("{val:x?}"), "U8<8, 4>(14)");
    assert_eq!(format!("{val:#X?}"), "U8<8, 4>(0x14)");
}
