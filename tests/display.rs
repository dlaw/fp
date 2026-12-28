use fp::*;

#[test]
fn display_all_types() {
    assert_eq!(format!("{}", fp!(I8<8, 4>, -2.5)), "-2.5");
    assert_eq!(format!("{}", fp!(U8<8, 4>, 3.25)), "3.25");
    assert_eq!(format!("{}", fp!(I16<12, 4, false>, -1.75)), "-1.75");
    assert_eq!(format!("{}", fp!(U16<12, 4>, 10.5)), "10.5");
    assert_eq!(format!("{}", fp!(I32<16, 8>, 0.0)), "0");
    assert_eq!(format!("{}", fp!(U32<16, 8>, 42.125)), "42.125");
    assert_eq!(format!("{}", fp!(I64<32, 16>, -123.5)), "-123.5");
    assert_eq!(format!("{}", fp!(U64<32, 16>, 123.5)), "123.5");
    assert_eq!(format!("{}", fp!(I128<64, 8>, -0.25)), "-0.25");
    assert_eq!(format!("{}", fp!(U128<64, 8>, 0.25)), "0.25");
    assert_eq!(format!("{}", fp!(Isize<16, 4>, -4.5)), "-4.5");
    assert_eq!(format!("{}", fp!(Usize<16, 4>, 4.5)), "4.5");
}

#[test]
fn display_format_specifiers() {
    let pos = fp!(I32<16, 8>, 3.5);
    let neg = fp!(I32<16, 8, false>, -3.5);
    let frac = fp!(U16<12, 4>, 1.125);

    assert_eq!(format!("{pos:.0}"), format!("{:.0}", pos.as_f64()));
    assert_eq!(format!("{pos:.3}"), "3.500");
    assert_eq!(format!("{frac:.2}"), "1.12");
    assert_eq!(format!("{pos:+.2}"), "+3.50");
    assert_eq!(format!("{neg:+.2}"), "-3.50");
    assert_eq!(format!("{pos:>8.2}"), "    3.50");
    assert_eq!(format!("{pos:<8.2}"), "3.50    ");
    assert_eq!(format!("{pos:^8.2}"), "  3.50  ");
    assert_eq!(format!("{pos:*>8.2}"), "****3.50");
    assert_eq!(format!("{pos:+08.2}"), "+0003.50");
    assert_eq!(format!("{neg:08.2}"), "-0003.50");
}

#[test]
fn display_extreme_shifts() {
    let huge: U8<8, -2000> = U8::new(1).unwrap();
    let neg_huge: I8<8, -2000> = I8::new(-1).unwrap();
    let tiny: U8<8, 2000> = U8::new(1).unwrap();

    assert_eq!(format!("{huge}"), "inf");
    assert_eq!(format!("{neg_huge}"), "-inf");
    assert_eq!(format!("{tiny}"), "0");
}
