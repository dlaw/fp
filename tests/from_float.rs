use fp::*;

// Largest shift where 2^-shift is still representable (smallest subnormal).
const MAX_F32_SHIFT: i32 = f32::MANTISSA_DIGITS as i32 - f32::MIN_EXP;
const MAX_F64_SHIFT: i32 = f64::MANTISSA_DIGITS as i32 - f64::MIN_EXP;

// Tests `try_from_f32` / `try_from_f64`, `from_f32_unchecked` / `from_f64_unchecked`, and
// `TryFrom<f32>` / `TryFrom<f64>` across typical values, exact/inexact bounds,
// zero-only types, overflowing bounds, and ±infinity.
#[test]
fn from_float() {
    // Typical values, fractional truncation toward zero, unchecked conversions, and TryFrom
    assert_eq!(I8::<8, 4>::try_from_f32(-2.5), Ok(I8::new(-40).unwrap()));
    assert_eq!(I8::<8, 4>::try_from_f32(1.99), Ok(I8::new(31).unwrap()));
    assert_eq!(I8::<8, 4>::try_from_f32(-1.99), Ok(I8::new(-31).unwrap()));
    assert_eq!(U16::<12, 4>::try_from_f64(1.25), Ok(U16::new(20).unwrap()));
    assert_eq!(unsafe { I8::<8, 4>::from_f32_unchecked(-2.5) }, I8::new(-40).unwrap());
    assert_eq!(unsafe { U16::<12, 4>::from_f64_unchecked(1.25) }, U16::new(20).unwrap());
    assert_eq!(Isize::<8, 2>::try_from(1.5f32), Ok(Isize::new(6).unwrap()));
    assert_eq!(Usize::<8, 2>::try_from(1.5f64), Ok(Usize::new(6).unwrap()));
    assert_eq!(Usize::<8, 2>::try_from(-0.1f32), Err(RangeError::TooSmall));

    // Exact bounds at the mantissa limit (exact_bounds = true):
    // unsigned (MANTISSA_DIGITS), signed FULL and !FULL (MANTISSA_DIGITS + 1)
    assert_eq!(U32::<24, 0>::try_from_f32(16_777_215.0), Ok(U32::MAX));
    assert_eq!(U32::<24, 0>::try_from_f32(16_777_216.0), Err(RangeError::TooLarge));
    assert_eq!(U32::<24, 0>::try_from_f32(-0.0), Ok(U32::ZERO));
    assert_eq!(I32::<25, 0, true>::try_from_f32(-16_777_216.0), Ok(I32::MIN));
    assert_eq!(I32::<25, 0, true>::try_from_f32(16_777_215.0), Ok(I32::MAX));
    assert_eq!(I32::<25, 0, true>::try_from_f32(16_777_216.0), Err(RangeError::TooLarge));
    assert_eq!(I32::<25, 0, false>::try_from_f32(-16_777_215.0), Ok(I32::MIN));
    assert_eq!(I32::<25, 0, false>::try_from_f32(-16_777_216.0), Err(RangeError::TooSmall));
    assert_eq!(U64::<53, 0>::try_from_f64(9_007_199_254_740_991.0), Ok(U64::MAX));
    assert_eq!(U64::<53, 0>::try_from_f64(9_007_199_254_740_992.0), Err(RangeError::TooLarge));
    assert_eq!(I64::<54, 0, false>::try_from_f64(-9_007_199_254_740_991.0), Ok(I64::MIN));
    assert_eq!(I64::<54, 0, false>::try_from_f64(-9_007_199_254_740_992.0), Err(RangeError::TooSmall));

    // Fractional overshoot past integer bound (must reject before truncating toward zero)
    assert_eq!(I8::<4, 0, true>::try_from_f32(7.5), Err(RangeError::TooLarge));
    assert_eq!(I8::<4, 0, true>::try_from_f32(-8.5), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, 0, false>::try_from_f32(-127.5), Err(RangeError::TooSmall));

    // Tiny values that underflow to 0 on division by lsb(SHIFT) (sign checked before scaling)
    assert_eq!(U8::<4, -100>::try_from_f32(-1e-30), Err(RangeError::TooSmall));
    assert_eq!(I8::<1, -127, true>::try_from_f32(1e-40), Err(RangeError::TooLarge));
    assert_eq!(I8::<1, -127, true>::try_from_f32(-1e-40), Ok(I8::ZERO));
    assert_eq!(I8::<1, -127, true>::try_from_f32(-2_f32.powi(127)), Ok(I8::MIN));
    assert_eq!(I8::<1, -127, true>::try_from_f32(-f32::MAX), Err(RangeError::TooSmall));

    // Exact ±F::MAX bounds (exact_bounds = true)
    assert_eq!(U32::<24, -104>::try_from_f32(f32::MAX), Ok(U32::MAX));
    assert_eq!(I64::<25, -104, false>::try_from_f32(f32::MIN), Ok(I64::MIN));
    assert_eq!(I64::<25, -104, false>::try_from_f32(f32::MAX), Ok(I64::MAX));
    assert_eq!(I64::<54, -971, false>::try_from_f64(f64::MIN), Ok(I64::MIN));
    assert_eq!(I64::<54, -971, false>::try_from_f64(f64::MAX), Ok(I64::MAX));

    // Exact subnormal / MAX_SHIFT bounds (exact_bounds = true)
    assert_eq!(U32::<24, MAX_F32_SHIFT>::try_from_f32(f32::from_bits((1 << 24) - 1)), Ok(U32::MAX));
    assert_eq!(U32::<24, MAX_F32_SHIFT>::try_from_f32(f32::from_bits(1 << 24)), Err(RangeError::TooLarge));
    assert_eq!(I16::<2, MAX_F32_SHIFT>::try_from_f32(-f32::from_bits(1)), Ok(I16::new(-1).unwrap()));
    assert_eq!(U64::<53, MAX_F64_SHIFT>::try_from_f64(f64::from_bits((1 << 53) - 1)), Ok(U64::MAX));
    assert_eq!(U64::<53, MAX_F64_SHIFT>::try_from_f64(f64::from_bits(1 << 53)), Err(RangeError::TooLarge));

    // Inexact / wide threshold (exact_bounds = false): rounded as_float(MAX) is exclusive,
    // while signed MIN is inclusive for FULL = true (exact power of two) and exclusive for !FULL
    assert_eq!(U32::<25, 0>::try_from_f32(2_f32.powi(25)), Err(RangeError::TooLarge));
    assert_eq!(U32::<25, 0>::try_from_f32(((1u32 << 25) - 2) as f32).unwrap().raw(), (1 << 25) - 2);
    assert_eq!(I32::<26, 0, true>::try_from_f32(-2_f32.powi(25)), Ok(I32::MIN));
    assert_eq!(I32::<26, 0, false>::try_from_f32(-2_f32.powi(25)), Err(RangeError::TooSmall));
    assert_eq!(
        I32::<26, 0, false>::try_from_f32(-(((1i32 << 25) - 2) as f32)).unwrap().raw(),
        -((1 << 25) - 2),
    );
    assert_eq!(I64::<55, 0, true>::try_from_f64(-2_f64.powi(54)), Ok(I64::MIN));
    assert_eq!(I64::<55, 0, false>::try_from_f64(-2_f64.powi(54)), Err(RangeError::TooSmall));
    assert_eq!(
        I64::<55, 0, false>::try_from_f64(-(((1i64 << 54) - 2) as f64)).unwrap().raw(),
        -((1 << 54) - 2),
    );

    // Wide primitive integers (tests primitive Num impls with exclusive power-of-two bounds)
    assert_eq!(i32::try_from_f32(-2_f32.powi(31)), Ok(i32::MIN));
    assert_eq!(i32::try_from_f32(2_f32.powi(31)), Err(RangeError::TooLarge));
    assert_eq!(i32::try_from_f32(2147483520.0), Ok(2147483520));
    assert_eq!(i64::try_from_f64(-2_f64.powi(63)), Ok(i64::MIN));
    assert_eq!(i64::try_from_f64(2_f64.powi(63)), Err(RangeError::TooLarge));
    assert_eq!(u128::try_from_f32(f32::MAX), Ok(0u128.wrapping_sub(1u128 << 104)));
    assert_eq!(u128::try_from_f64(2_f64.powi(128)), Err(RangeError::TooLarge));

    // Wide 128-bit preshift (U128<128, S >= 1>), 128-bit !FULL, and wide MAX_SHIFT bounds
    assert_eq!(U128::<128, 1>::try_from_f32(2_f32.powi(127)), Err(RangeError::TooLarge));
    assert_eq!(
        U128::<128, 1>::try_from_f32(f32::MAX * 0.5).unwrap().raw(),
        0u128.wrapping_sub(1u128 << 104),
    );
    assert_eq!(U128::<128, MAX_F32_SHIFT>::try_from_f32(2_f32.powi(-21)), Err(RangeError::TooLarge));
    assert_eq!(
        U128::<128, MAX_F32_SHIFT>::try_from_f32(f32::from_bits(2_f32.powi(-21).to_bits() - 1))
            .unwrap()
            .raw(),
        0u128.wrapping_sub(1u128 << 104),
    );
    assert_eq!(I128::<128, 0, false>::try_from_f32(-2_f32.powi(127)), Err(RangeError::TooSmall));
    assert_eq!(
        I128::<128, 0, false>::try_from_f32(f32::from_bits((-2_f32.powi(127)).to_bits() - 1))
            .unwrap()
            .raw(),
        i128::MIN + (1i128 << 103),
    );
    assert_eq!(U32::<25, MAX_F32_SHIFT>::try_from_f32(2_f32.powi(-124)), Err(RangeError::TooLarge));
    assert_eq!(
        U32::<25, MAX_F32_SHIFT>::try_from_f32(f32::from_bits(2_f32.powi(-124).to_bits() - 1))
            .unwrap()
            .raw(),
        (1 << 25) - 2,
    );
    assert_eq!(U64::<54, MAX_F64_SHIFT>::try_from_f64(2_f64.powi(-1020)), Err(RangeError::TooLarge));
    assert_eq!(
        U64::<54, MAX_F64_SHIFT>::try_from_f64(f64::from_bits(2_f64.powi(-1020).to_bits() - 1))
            .unwrap()
            .raw(),
        (1u64 << 54) - 2,
    );

    // Zero-only types (0-bit and 1-bit !FULL): min == max == 0.0; accepts -0.0, rejects ±tiny
    assert_eq!(I16::<0, -127>::try_from_f32(-0.0), Ok(I16::ZERO));
    assert_eq!(I16::<0, -127>::try_from_f32(-1e-40), Err(RangeError::TooSmall));
    assert_eq!(I16::<0, -127>::try_from_f32(1e-40), Err(RangeError::TooLarge));
    assert_eq!(I8::<1, 0, false>::try_from_f32(-0.0), Ok(I8::ZERO));
    assert_eq!(I8::<1, 0, false>::try_from_f32(-1e-40), Err(RangeError::TooSmall));
    assert_eq!(I8::<1, 0, false>::try_from_f32(1e-40), Err(RangeError::TooLarge));

    // Overflowing bounds (as_float(MIN/MAX) == ±inf): finite ±F::MAX accepted
    assert_eq!(I8::<8, -127>::try_from_f32(f32::MIN).unwrap().raw(), -1);
    assert_eq!(I8::<8, -127>::try_from_f32(f32::MAX).unwrap().raw(), 1);
    assert_eq!(U32::<25, -103>::try_from_f32(f32::MAX).unwrap().raw(), (1 << 25) - 2);
    assert_eq!(I32::<26, -103, false>::try_from_f32(f32::MIN).unwrap().raw(), -((1 << 25) - 2));
    assert_eq!(I128::<128, -1>::try_from_f32(f32::MIN).unwrap().raw(), i128::MIN + (1i128 << 103));
    assert_eq!(I8::<8, -1023>::try_from_f64(f64::MIN).unwrap().raw(), -1);
    assert_eq!(I8::<8, -1023>::try_from_f64(f64::MAX).unwrap().raw(), 1);

    // ±infinity returns TooSmall / TooLarge on normal, zero-only, and overflowing-bound types
    // (the overflowing cases verify `min.is_finite()` / `max.is_finite()` in the Equal arm)
    assert_eq!(I8::<8, 0>::try_from_f32(f32::NEG_INFINITY), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, 0>::try_from_f32(f32::INFINITY), Err(RangeError::TooLarge));
    assert_eq!(I16::<0, -127>::try_from_f32(f32::NEG_INFINITY), Err(RangeError::TooSmall));
    assert_eq!(I16::<0, -127>::try_from_f32(f32::INFINITY), Err(RangeError::TooLarge));
    assert_eq!(I8::<8, -127>::try_from_f32(f32::NEG_INFINITY), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, -127>::try_from_f32(f32::INFINITY), Err(RangeError::TooLarge));
    assert_eq!(I128::<128, -1>::try_from_f32(f32::NEG_INFINITY), Err(RangeError::TooSmall));
    assert_eq!(U128::<128, 0>::try_from_f32(f32::INFINITY), Err(RangeError::TooLarge));
    assert_eq!(I8::<8, -1023>::try_from_f64(f64::NEG_INFINITY), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, -1023>::try_from_f64(f64::INFINITY), Err(RangeError::TooLarge));

    // NaN returns NotANumber (the `(false, false)` match arm)
    assert_eq!(I8::<8, 0>::try_from_f32(f32::NAN), Err(RangeError::NotANumber));
    assert_eq!(U64::<64, 0>::try_from_f64(f64::NAN), Err(RangeError::NotANumber));
}

#[test]
fn const_try_from_f64() {
    macro_rules! check_const {
        ($T:ty, $val:expr, $expected:expr) => {{
            const RES: Result<$T, RangeError> = <$T>::try_from_f64($val);
            assert_eq!(RES, $expected);
            assert_eq!(RES, <$T as Num>::try_from_f64($val));
        }};
    }

    // All fp types usable in const context
    check_const!(I8<8, 4>, -2.5, Ok(I8::new(-40).unwrap()));
    check_const!(U8<8, 4>, 1.25, Ok(U8::new(20).unwrap()));
    check_const!(I16<12, 4>, -1.99, Ok(I16::new(-31).unwrap()));
    check_const!(U16<12, 4>, 1.99, Ok(U16::new(31).unwrap()));
    check_const!(I32<16, 8>, 3.5, Ok(I32::new(896).unwrap()));
    check_const!(U32<16, 8>, 3.5, Ok(U32::new(896).unwrap()));
    check_const!(I64<54, 0, false>, -9_007_199_254_740_991.0, Ok(I64::MIN));
    check_const!(U64<53, 0>, 9_007_199_254_740_991.0, Ok(U64::MAX));
    check_const!(I128<128, 0, true>, -170_141_183_460_469_231_731_687_303_715_884_105_728.0, Ok(I128::MIN));
    check_const!(U128<128, 0>, 340_282_366_920_938_463_463_374_607_431_768_211_456.0, Err(RangeError::TooLarge));
    check_const!(Isize<8, 2>, -1.5, Ok(Isize::new(-6).unwrap()));
    check_const!(Usize<8, 2>, 1.5, Ok(Usize::new(6).unwrap()));

    // Exact/inexact bounds, FULL = false, zero-only, subnormal MAX_SHIFT, overflowing MIN_SHIFT
    check_const!(I64<54, 0, false>, -9_007_199_254_740_992.0, Err(RangeError::TooSmall));
    check_const!(U64<53, 0>, 9_007_199_254_740_992.0, Err(RangeError::TooLarge));
    check_const!(I64<55, 0, true>, -(1i64 << 54) as f64, Ok(I64::MIN));
    check_const!(I64<55, 0, false>, -(1i64 << 54) as f64, Err(RangeError::TooSmall));
    check_const!(U64<53, MAX_F64_SHIFT>, f64::from_bits((1 << 53) - 1), Ok(U64::MAX));
    check_const!(U64<53, MAX_F64_SHIFT>, f64::from_bits(1 << 53), Err(RangeError::TooLarge));
    check_const!(I8<8, -1023>, f64::MIN, Ok(I8::new(-1).unwrap()));
    check_const!(I8<8, -1023>, f64::MAX, Ok(I8::new(1).unwrap()));
    check_const!(I8<8, -1023>, f64::NEG_INFINITY, Err(RangeError::TooSmall));
    check_const!(I8<8, -1023>, f64::INFINITY, Err(RangeError::TooLarge));
    check_const!(I16<0, -1023>, -0.0, Ok(I16::ZERO));
    check_const!(I16<0, -1023>, 1e-300, Err(RangeError::TooLarge));
    check_const!(I8<1, 0, false>, -0.0, Ok(I8::ZERO));
    check_const!(I8<1, 0, false>, -1e-300, Err(RangeError::TooSmall));
    check_const!(I8<8, 0>, f64::NAN, Err(RangeError::NotANumber));
}
