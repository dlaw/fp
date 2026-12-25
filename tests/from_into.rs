use fp::*;

#[test]
fn good_conversions() {
    let _: I16<7, 0> = I32::<6, 0>::new(5).unwrap().into_fp();
    let _: I32<8, 0> = 125i8.into_fp();
    let _: u16 = U32::<16, 0>::new(5).unwrap().into_fp();
    let _: I8<8, 0, true> = I8::<8, 0, false>::MIN.into_fp();
    let _: I8<8, 0, false> = I8::<7, 0, true>::MIN.into_fp();
    let _: U8<8, 0> = U8::<7, 0>::MAX.into_fp();
    let _: I8<8, 0, false> = U8::<7, 0>::MAX.into_fp();
}

#[test]
fn from_fp_shifts() {
    // Left shifts (ds > 0), same and cross raw types
    assert_eq!(U8::<4, 0>::new(15).unwrap().into_fp::<U8<8, 4>>().raw(), 240);
    assert_eq!(U8::<4, 0>::new(15).unwrap().into_fp::<I16<9, 4, false>>().raw(), 240);
    assert_eq!(I8::<4, 0, true>::MIN.into_fp::<I16<8, 4, true>>().raw(), -128);
    assert_eq!(I8::<4, 0, false>::MIN.into_fp::<I8<8, 4, false>>().raw(), -112);
    assert_eq!(I8::<4, -2, true>::MIN.into_fp::<I16<10, 4, true>>().raw(), -512);
    // Zero-bit source left-shifted by >= Self::Raw::BITS
    assert_eq!(U8::<0, 0>::ZERO.into_fp::<U8<8, 8>>(), U8::ZERO);
    assert_eq!(I8::<0, 0>::ZERO.into_fp::<I8<8, 8>>(), I8::ZERO);
}

#[test]
fn try_from_fp_conversions() {
    // Same shift (ds == 0): signed -> unsigned, narrowing, FULL = false
    assert_eq!(U8::<8, 0>::try_from_fp(I8::<8, 0>::new(0).unwrap()), Ok(U8::ZERO));
    assert_eq!(U8::<8, 0>::try_from_fp(I8::<8, 0>::MAX), Ok(U8::new(127).unwrap()));
    assert_eq!(U8::<8, 0>::try_from_fp(I8::<8, 0>::new(-1).unwrap()), Err(RangeError::TooSmall));
    assert_eq!(U8::<4, 0>::try_from_fp(I16::<16, 0>::new(16).unwrap()), Err(RangeError::TooLarge));
    assert_eq!(U8::<4, 0>::try_from_fp(I16::<16, 0>::new(-1000).unwrap()), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, 0, false>::try_from_fp(I8::<8, 0, true>::MIN), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, 0, false>::try_from_fp(I8::<8, 0, true>::new(-127).unwrap()), Ok(I8::MIN));
    assert_eq!(I8::<8, 0>::try_from_fp(U16::<16, 0>::new(128).unwrap()), Err(RangeError::TooLarge));

    // Left shifts (ds > 0): exact boundary checks with FULL = true and FULL = false
    // I8<8, 2, true>: MIN = -128 (-32 << 2), MAX = 127 (31 << 2 = 124)
    assert_eq!(I8::<8, 2, true>::try_from_fp(I16::<16, 0>::new(-32).unwrap()), Ok(I8::MIN));
    assert_eq!(I8::<8, 2, true>::try_from_fp(I16::<16, 0>::new(-33).unwrap()), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, 2, true>::try_from_fp(I16::<16, 0>::new(31).unwrap()), Ok(I8::new(124).unwrap()));
    assert_eq!(I8::<8, 2, true>::try_from_fp(I16::<16, 0>::new(32).unwrap()), Err(RangeError::TooLarge));
    // I8<8, 2, false>: MIN = -127, so -32 << 2 = -128 is TooSmall, -31 << 2 = -124 fits
    assert_eq!(I8::<8, 2, false>::try_from_fp(I16::<16, 0>::new(-32).unwrap()), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, 2, false>::try_from_fp(I16::<16, 0>::new(-31).unwrap()), Ok(I8::new(-124).unwrap()));
    // I8<1, 2, true>: MIN = -1, MAX = 0; only 0 fits when shifted left by 2
    assert_eq!(I8::<1, 2, true>::try_from_fp(I8::<4, 0>::new(-1).unwrap()), Err(RangeError::TooSmall));
    assert_eq!(I8::<1, 2, true>::try_from_fp(I8::<4, 0>::ZERO), Ok(I8::ZERO));
    assert_eq!(I8::<1, 2, true>::try_from_fp(I8::<4, 0>::new(1).unwrap()), Err(RangeError::TooLarge));
    // Source raw out of destination Raw range before shift
    assert_eq!(I8::<8, 1>::try_from_fp(I16::<16, 0>::MIN), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, 1>::try_from_fp(I16::<16, 0>::MAX), Err(RangeError::TooLarge));
    assert_eq!(U8::<8, 1>::try_from_fp(I16::<16, 0>::new(-1).unwrap()), Err(RangeError::TooSmall));
    assert_eq!(U8::<8, 1>::try_from_fp(U16::<16, 0>::new(127).unwrap()), Ok(U8::new(254).unwrap()));
    assert_eq!(U8::<8, 1>::try_from_fp(U16::<16, 0>::new(128).unwrap()), Err(RangeError::TooLarge));

    // Left shift >= Self::Raw::BITS: only 0 fits
    assert_eq!(I8::<8, 8>::try_from_fp(I8::<8, 0>::ZERO), Ok(I8::ZERO));
    assert_eq!(I8::<8, 8>::try_from_fp(I8::<8, 0>::new(1).unwrap()), Err(RangeError::TooLarge));
    assert_eq!(I8::<8, 8>::try_from_fp(I8::<8, 0>::new(-1).unwrap()), Err(RangeError::TooSmall));
    assert_eq!(U8::<8, 100>::try_from_fp(I8::<8, -100>::ZERO), Ok(U8::ZERO));
    assert_eq!(U8::<8, 100>::try_from_fp(I8::<8, -100>::new(-1).unwrap()), Err(RangeError::TooSmall));
    assert_eq!(U8::<8, 100>::try_from_fp(I8::<8, -100>::new(1).unwrap()), Err(RangeError::TooLarge));

    // try_into_fp helper
    let r: Result<U8<4, 0>, RangeError> = I8::<8, 0>::new(7).unwrap().try_into_fp();
    assert_eq!(r, Ok(U8::new(7).unwrap()));
}

#[test]
fn set_bits_and_saturate() {
    let neg = I8::<5, 2>::new(-9).unwrap();
    let pos = I8::<5, 2>::new(8).unwrap();
    let fit = I8::<5, 2>::new(-8).unwrap();
    assert_eq!(neg.set_bits::<I8<4, 2>>(), Err(RangeError::TooSmall));
    assert_eq!(pos.set_bits::<I8<4, 2>>(), Err(RangeError::TooLarge));
    assert_eq!(fit.set_bits::<I8<4, 2>>(), Ok(I8::MIN));
    assert_eq!(fit.set_bits::<I8<4, 2, false>>(), Err(RangeError::TooSmall));
    assert_eq!(fit.saturate::<I8<4, 2, false>>(), I8::MIN);
    assert_eq!(neg.saturate::<I8<4, 2>>(), I8::MIN);
    assert_eq!(pos.saturate::<I8<4, 2>>(), I8::MAX);
    assert_eq!(fit.saturate::<I8<4, 2>>(), I8::MIN);
    assert_eq!(U8::<4, 0>::new(9).unwrap().saturate::<U8<3, 0>>(), U8::MAX);
}

#[test]
fn shifts_and_truncate() {
    // Shifts change only the type-level shift (raw value unchanged)
    let x = I8::<4, 2>::new(-5).unwrap();
    assert_eq!(x.shl::<3, I8<4, -1>>().raw(), -5);
    assert_eq!(x.shl::<-3, I8<4, 5>>().raw(), -5);
    assert_eq!(x.shr::<3, I8<4, 5>>().raw(), -5);
    assert_eq!(x.shr::<-3, I8<4, -1>>().raw(), -5);

    // Truncate right-shifts raw bits and reduces shift to match
    assert_eq!(I8::<4, 4>::new(-1).unwrap().truncate::<4, I8<1, 0>>().raw(), -1);
    assert_eq!(I8::<4, 4, false>::MIN.truncate::<1, I8<3, 3, true>>().raw(), -4);
    assert_eq!(I8::<0, 4>::ZERO.truncate::<4, I8<1, 0>>(), I8::ZERO);
    assert_eq!(U8::<4, 4>::MAX.truncate::<4, U8<0, 0>>(), U8::ZERO);
}
