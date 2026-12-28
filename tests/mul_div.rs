fn validate_mul<A: fp::Num, B: fp::Num, C: fp::Num>()
where
    C::Raw: TryFrom<A::Raw> + TryFrom<B::Raw>,
{
    for a in [A::MIN, A::MAX] {
        for b in [B::MIN, B::MAX] {
            assert!(a.mul::<B, C>(b) >= C::MIN);
            assert!(a.mul::<B, C>(b) <= C::MAX);
        }
    }
}

#[test]
fn mul_limits() {
    use fp::*;

    validate_mul::<I32<4, 0, true>, I32<5, 0, true>, I32<9, 0, false>>();
    validate_mul::<I32<4, 0, true>, U32<5, 0>, I32<9, 0, false>>();
    validate_mul::<U32<4, 0>, I32<5, 0, true>, I32<9, 0, false>>();
    validate_mul::<U32<4, 0>, U32<5, 0>, U32<9, 0>>();

    // FULL = false saves 1 bit on signed * signed
    validate_mul::<I8<4, 0, false>, I8<5, 0, true>, I8<8, 0, false>>();
    validate_mul::<I8<4, 0, true>, I8<5, 0, false>, I8<8, 0, false>>();
    validate_mul::<I8<4, 0, false>, I8<5, 0, false>, I8<8, 0, false>>();
    validate_mul::<I128<65, 0, false>, I128<64, 0, true>, I128<128, 0, false>>();

    // Mixed raw widths, U * U -> I, and BITS = 0 operand wider than Output::Raw
    assert_eq!(U8::<8, 0>::MAX.mul::<U8<8, 0>, U16<16, 0>>(U8::MAX).raw(), 65025);
    assert_eq!(U8::<4, 0>::MAX.mul::<U8<4, 0>, I16<9, 0, false>>(U8::MAX).raw(), 225);
    assert_eq!(U16::<16, 0>::MAX.mul::<I8<0, 0>, I16<16, 0, false>>(I8::ZERO), I16::ZERO);
}

#[test]
fn div_limits() {
    use fp::*;

    // I / U with MSB-set unsigned divisors and MIN / 1
    assert_eq!(I8::<8, 3, true>::MIN.div::<U8<8, 1>, I8<8, 2, true>>(U8::new(1).unwrap()).raw(), i8::MIN);
    assert_eq!(I8::<8, 3, false>::MIN.div::<U8<8, 1>, I8<8, 2, false>>(U8::new(1).unwrap()).raw(), -127);
    assert_eq!(I8::<8, 0, true>::MIN.div::<U8<8, 0>, I8<8, 0, true>>(U8::new(128).unwrap()).raw(), -1);
    assert_eq!(I8::<8, 0, true>::MIN.div::<U8<8, 0>, I8<8, 0, true>>(U8::new(129).unwrap()).raw(), 0);
    assert_eq!(I8::<8, 0, true>::MIN.div::<U8<8, 0>, I8<8, 0, true>>(U8::new(255).unwrap()).raw(), 0);
    assert_eq!(I8::<7, 0>::new(60).unwrap().div::<U8<8, 0>, I8<7, 0>>(U8::new(200).unwrap()).raw(), 0);
    assert_eq!(I8::<7, 0>::new(-60).unwrap().div::<U8<8, 0>, I8<7, 0>>(U8::new(200).unwrap()).raw(), 0);
    assert_eq!(I128::<128, 0, true>::MIN.div::<U128<128, 0>, I128<128, 0, true>>(U128::new(1).unwrap()).raw(), i128::MIN);
    assert_eq!(I128::<128, 0, true>::MIN.div::<U128<128, 0>, I128<128, 0, true>>(U128::new(1 << 127).unwrap()).raw(), -1);
    assert_eq!(I128::<128, 0, true>::MIN.div::<U128<128, 0>, I128<128, 0, true>>(U128::MAX).raw(), 0);

    // I / U with narrow unsigned divisors (BITS < Output::Raw::BITS fast path)
    assert_eq!(I8::<8, 3, true>::MIN.div::<U8<7, 1>, I8<8, 2, true>>(U8::new(1).unwrap()).raw(), i8::MIN);
    assert_eq!(I8::<8, 0, true>::MIN.div::<U8<7, 0>, I8<8, 0, true>>(U8::MAX).raw(), -1);
    assert_eq!(I8::<8, 0, true>::MAX.div::<U8<7, 0>, I8<8, 0, true>>(U8::MAX).raw(), 1);
    assert_eq!(I128::<128, 0, true>::MIN.div::<U128<127, 0>, I128<128, 0, true>>(U128::new(1).unwrap()).raw(), i128::MIN);
    assert_eq!(I128::<128, 0, true>::MIN.div::<U128<127, 0>, I128<128, 0, true>>(U128::MAX).raw(), -1);

    // Mixed raw widths (including divisors wider than Output::Raw and U / U -> I)
    assert_eq!(U8::<8, 0>::new(200).unwrap().div::<I8<8, 0>, I16<9, 0, false>>(I8::new(2).unwrap()).raw(), 100);
    assert_eq!(U8::<8, 0>::new(200).unwrap().div::<I8<8, 0>, I16<9, 0, false>>(I8::new(-2).unwrap()).raw(), -100);
    assert_eq!(U8::<8, 0>::MAX.div::<I8<8, 0, true>, I16<9, 0, false>>(I8::MIN).raw(), -1);
    assert_eq!(U8::<8, 0>::MAX.div::<U32<32, 0>, U8<8, 0>>(U32::new(300).unwrap()).raw(), 0);
    assert_eq!(U8::<8, 0>::MAX.div::<U32<32, 0>, U8<8, 0>>(U32::new(5).unwrap()).raw(), 51);
    assert_eq!(I8::<8, 0, true>::MIN.div::<U32<32, 0>, I8<8, 0, true>>(U32::new(128).unwrap()).raw(), -1);
    assert_eq!(I8::<8, 0, true>::MIN.div::<U32<32, 0>, I8<8, 0, true>>(U32::new(129).unwrap()).raw(), 0);
    assert_eq!(I8::<8, 0, true>::MIN.div::<I32<32, 0>, I16<9, 0, false>>(I32::new(-100_000).unwrap()).raw(), 0);
    assert_eq!(U8::<7, 0>::MAX.div::<U8<4, 0>, I8<8, 0, false>>(U8::new(2).unwrap()).raw(), 63);

    // U / I, I / I, U / U boundary quotients (and zero-growth I<B, false> / I)
    assert_eq!(U8::<7, 2>::MAX.div::<I8<8, 5>, I8<8, -3, false>>(I8::new(-1).unwrap()).raw(), -127);
    assert_eq!(I8::<7, 0, true>::MIN.div::<I8<8, 0>, I8<8, 0, false>>(I8::new(-1).unwrap()).raw(), 64);
    assert_eq!(I8::<8, 0, false>::MIN.div::<I8<8, 0>, I8<8, 0, false>>(I8::new(-1).unwrap()).raw(), 127);
    assert_eq!(I128::<128, 0, false>::MIN.div::<I128<128, 0>, I128<128, 0, false>>(I128::new(-1).unwrap()).raw(), i128::MAX);
    assert_eq!(U8::<8, 0>::MAX.div::<U8<8, 0>, U8<8, 0>>(U8::new(1).unwrap()).raw(), u8::MAX);
}
