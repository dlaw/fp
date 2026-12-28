use fp::*;

#[test]
fn set_bits_and_saturate() {
    let neg = I8::<5, 2>::new(-9).unwrap();
    let pos = I8::<5, 2>::new(8).unwrap();
    let fit = I8::<5, 2>::new(-8).unwrap();
    assert_eq!(neg.set_bits::<I8<4, 2, true>>(), Err(RangeError::TooSmall));
    assert_eq!(pos.set_bits::<I8<4, 2, true>>(), Err(RangeError::TooLarge));
    assert_eq!(fit.set_bits::<I8<4, 2, true>>(), Ok(I8::MIN));
    assert_eq!(fit.set_bits::<I8<4, 2, false>>(), Err(RangeError::TooSmall));
    assert_eq!(fit.saturate::<I8<4, 2, false>>(), I8::MIN);
    assert_eq!(neg.saturate::<I8<4, 2, true>>(), I8::MIN);
    assert_eq!(pos.saturate::<I8<4, 2, true>>(), I8::MAX);
    assert_eq!(fit.saturate::<I8<4, 2, true>>(), I8::MIN);
    assert_eq!(U8::<4, 0>::new(9).unwrap().saturate::<U8<3, 0>>(), U8::MAX);

    // Cross-width and mixed-signedness set_bits, set_bits_unchecked, and saturate
    assert_eq!(I16::<16, 0>::new(1000).unwrap().set_bits::<I8<8, 0>>(), Err(RangeError::TooLarge));
    assert_eq!(I16::<16, 0>::new(-1000).unwrap().set_bits::<I8<8, 0>>(), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, 0>::new(-1).unwrap().set_bits::<U8<8, 0>>(), Err(RangeError::TooSmall));
    assert_eq!(U8::<8, 0>::new(200).unwrap().set_bits::<I8<8, 0>>(), Err(RangeError::TooLarge));
    assert_eq!(U16::<16, 0>::new(127).unwrap().set_bits::<I8<8, 0>>(), Ok(I8::MAX));
    assert_eq!(unsafe { U16::<16, 0>::new(127).unwrap().set_bits_unchecked::<I8<8, 0>>() }, I8::MAX);
    assert_eq!(I16::<16, 0>::new(1000).unwrap().saturate::<I8<8, 0>>(), I8::MAX);
    assert_eq!(I16::<16, 0>::new(-1000).unwrap().saturate::<I8<8, 0, false>>(), I8::MIN);
    assert_eq!(I8::<8, 0>::new(-5).unwrap().saturate::<U8<4, 0>>(), U8::ZERO);
    assert_eq!(I16::<16, 0>::new(500).unwrap().saturate::<U8<4, 0>>(), U8::MAX);
    assert_eq!(U8::<8, 0>::new(200).unwrap().saturate::<I8<4, 0>>(), I8::MAX);
}
