use fp::*;

#[test]
fn fp_macro() {
    type Gain = I32<16, 8>;

    const C: I8<8, 4, false> = fp!(I8<8, 4, false>, -2.5);
    assert_eq!(C, I8::new(-40).unwrap());

    assert_eq!(fp!(I32<16, 8>, 3.5), I32::new(896).unwrap());
    assert_eq!(fp!(U16<12, 4>, 1.25), U16::new(20).unwrap());
    assert_eq!(fp!(Gain, 1.5), I32::new(384).unwrap());
    assert_eq!(fp!(fp::I16<12, 4>, -1.99), I16::new(-31).unwrap());
    assert_eq!(fp!(::fp::U8<8, 4>, 1.25,), U8::new(20).unwrap());

    // Inferred const generic parameters (bare and qualified paths)
    let inferred: I32<16, 8> = fp!(I32, 3.5);
    assert_eq!(inferred, I32::new(896).unwrap());
    let inferred_qual: U16<12, 4> = fp!(fp::U16, 1.25);
    assert_eq!(inferred_qual, U16::new(20).unwrap());
    let inferred_abs: I8<8, 4, false> = fp!(::fp::I8, -2.5);
    assert_eq!(inferred_abs, I8::new(-40).unwrap());
}
