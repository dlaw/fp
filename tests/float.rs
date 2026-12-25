use fp::*;

// Largest shift where 2^-shift is still representable (smallest subnormal).
const MAX_F32_SHIFT: i32 = f32::MANTISSA_DIGITS as i32 - f32::MIN_EXP;
const MAX_F64_SHIFT: i32 = f64::MANTISSA_DIGITS as i32 - f64::MIN_EXP;

// Tests exact `into_f32` / `into_f64` conversions and `Float::lsb` across
// typical values, normal/subnormal boundaries, max magnitude, and zero-bit shifts.
#[test]
fn into_float() {
    // Typical fractional fixed-point and primitive integer values
    assert_eq!(I16::<12, 4>::new(-40).unwrap().into_f32(), -2.5);
    assert_eq!(U16::<12, 4>::new(20).unwrap().into_f64(), 1.25);
    assert_eq!(i16::MIN.into_f32(), -32768.0);
    assert_eq!(u32::MAX.into_f64(), 4_294_967_295.0);

    // Full mantissa precision with non-power-of-two bit patterns (PI)
    assert_eq!(
        U128::<{ f32::MANTISSA_DIGITS }, { f32::MANTISSA_DIGITS as i32 - 2 }>::new(
            (core::f32::consts::PI * 2_f32.powi(f32::MANTISSA_DIGITS as i32 - 2)) as u128
        )
        .unwrap()
        .into_f32(),
        core::f32::consts::PI,
    );
    assert_eq!(
        U64::<{ f64::MANTISSA_DIGITS }, { f64::MANTISSA_DIGITS as i32 - 2 }>::new(
            (core::f64::consts::PI * 2_f64.powi(f64::MANTISSA_DIGITS as i32 - 2)) as u64
        )
        .unwrap()
        .into_f64(),
        core::f64::consts::PI,
    );

    // Float::lsb normal -> subnormal code-path switch (-MIN_EXP - 1 vs -MIN_EXP)
    assert_eq!(U8::<1, { -f32::MIN_EXP - 1 }>::new(1).unwrap().into_f32(), 2_f32.powi(f32::MIN_EXP + 1));
    assert_eq!(U8::<1, { -f32::MIN_EXP }>::new(1).unwrap().into_f32(), 2_f32.powi(f32::MIN_EXP));
    assert_eq!(U8::<1, { -f64::MIN_EXP - 1 }>::new(1).unwrap().into_f64(), 2_f64.powi(f64::MIN_EXP + 1));
    assert_eq!(U8::<1, { -f64::MIN_EXP }>::new(1).unwrap().into_f64(), 2_f64.powi(f64::MIN_EXP));

    // IEEE normal/subnormal boundary (MIN_POSITIVE vs largest single-bit subnormal)
    assert_eq!(U8::<1, { 1 - f32::MIN_EXP }>::new(1).unwrap().into_f32(), f32::MIN_POSITIVE);
    assert_eq!(U8::<1, { 2 - f32::MIN_EXP }>::new(1).unwrap().into_f32(), f32::from_bits(1 << 22));
    assert_eq!(U8::<1, { 1 - f64::MIN_EXP }>::new(1).unwrap().into_f64(), f64::MIN_POSITIVE);
    assert_eq!(U8::<1, { 2 - f64::MIN_EXP }>::new(1).unwrap().into_f64(), f64::from_bits(1 << 51));

    // Smallest signed subnormals and max-bit values at MAX_SHIFT
    assert_eq!(I16::<2, MAX_F32_SHIFT>::new(-1).unwrap().into_f32(), -f32::from_bits(1));
    assert_eq!(
        U32::<{ f32::MANTISSA_DIGITS }, MAX_F32_SHIFT>::MAX.into_f32(),
        f32::from_bits((1 << f32::MANTISSA_DIGITS) - 1),
    );
    assert_eq!(I64::<2, MAX_F64_SHIFT>::new(-1).unwrap().into_f64(), -f64::from_bits(1));
    assert_eq!(
        U64::<{ f64::MANTISSA_DIGITS }, MAX_F64_SHIFT>::MAX.into_f64(),
        f64::from_bits((1 << f64::MANTISSA_DIGITS) - 1),
    );

    // Minimum shift / maximum magnitude boundaries for unsigned, signed FULL, and signed !FULL
    assert_eq!(I8::<1, { 1 - f32::MAX_EXP }>::MIN.into_f32(), -2_f32.powi(127));
    assert_eq!(I8::<1, { 1 - f64::MAX_EXP }>::MIN.into_f64(), -2_f64.powi(1023));
    assert_eq!(U32::<24, -104>::MAX.into_f32(), f32::MAX);
    assert_eq!(U64::<53, -971>::MAX.into_f64(), f64::MAX);
    assert_eq!(I32::<25, -103>::MIN.into_f32(), -2_f32.powi(127));
    assert_eq!(I64::<54, -970>::MIN.into_f64(), -2_f64.powi(1023));
    assert_eq!(I64::<25, -104, false>::MIN.into_f32(), f32::MIN);
    assert_eq!(I64::<25, -104, false>::MAX.into_f32(), f32::MAX);
    assert_eq!(I64::<54, -971, false>::MIN.into_f64(), f64::MIN);
    assert_eq!(I64::<54, -971, false>::MAX.into_f64(), f64::MAX);

    // Zero-only types at and below MIN_SHIFT (exercises `else { F::ZERO }` to avoid 0 * inf = NaN)
    assert_eq!(I16::<0, { 1 - f32::MAX_EXP }>::ZERO.into_f32().to_bits(), 0.0f32.to_bits());
    assert_eq!(I16::<0, { -f32::MAX_EXP }>::ZERO.into_f32().to_bits(), 0.0f32.to_bits());
    assert_eq!(I8::<1, { -f32::MAX_EXP }, false>::ZERO.into_f32().to_bits(), 0.0f32.to_bits());
    assert_eq!(I16::<0, { -f64::MAX_EXP }>::ZERO.into_f64().to_bits(), 0.0f64.to_bits());
}

// Tests lossy `as_float` conversions across all three shift regimes:
// large left shifts (< MIN_SHIFT), medium shifts (with and without preshift),
// and large right shifts (>= MAX_SHIFT + BITS).
#[test]
fn as_float() {
    // Typical fractional and wide-integer lossy conversions (preshift == 0)
    assert_eq!(I32::<32, 16>::new(-3 << 15).unwrap().as_f32(), -1.5);
    assert_eq!(i32::MAX.as_f32(), i32::MAX as f32);
    assert_eq!(i64::MAX.as_f64(), i64::MAX as f64);

    // SHIFT < MIN_SHIFT: returns -inf / +0.0 / +inf without calling lsb
    assert_eq!(I32::<8, -128>::ZERO.as_f32().to_bits(), 0.0f32.to_bits());
    assert_eq!(I32::<8, -128>::new(1).unwrap().as_f32(), f32::INFINITY);
    assert_eq!(I32::<8, -128>::new(-1).unwrap().as_f32(), f32::NEG_INFINITY);
    assert_eq!(I32::<8, -1024>::ZERO.as_f64().to_bits(), 0.0f64.to_bits());
    assert_eq!(I32::<8, -1024>::new(1).unwrap().as_f64(), f64::INFINITY);
    assert_eq!(I32::<8, -1024>::new(-1).unwrap().as_f64(), f64::NEG_INFINITY);

    // Extreme i32::MIN shift (ensures no shift arithmetic overflow)
    assert_eq!(I32::<8, { i32::MIN }>::new(-1).unwrap().as_f32(), f32::NEG_INFINITY);
    assert_eq!(I32::<8, { i32::MIN }>::new(1).unwrap().as_f64(), f64::INFINITY);

    // U128<128, S>::as_f32 raw_overflow preshift: S <= 0 genuinely overflows to +inf,
    // while S >= 1 preshifts by 1 to avoid spurious +inf (truncating 1 LSB)
    let tie = 0u128.wrapping_sub(1u128 << 103);
    assert_eq!(U128::<128, -127>::new(1).unwrap().as_f32(), 2_f32.powi(127));
    assert_eq!(U128::<128, 0>::MAX.as_f32(), f32::INFINITY);
    assert_eq!(U128::<128, 1>::MAX.as_f32(), 2_f32.powi(127));
    assert_eq!(U128::<128, 1>::new(tie).unwrap().as_f32(), 2_f32.powi(127));
    assert_eq!(U128::<128, 1>::new(tie - 1).unwrap().as_f32(), f32::MAX * 0.5);
    assert_eq!(U128::<128, 149>::MAX.as_f32(), 2_f32.powi(-21));
    assert_eq!(U128::<128, 149>::new(1).unwrap().as_f32(), 0.0);
    assert_eq!(U128::<128, 149>::new(2).unwrap().as_f32(), f32::from_bits(2));

    // Medium shifts with lsb_underflow preshift (MAX_SHIFT < SHIFT < MAX_SHIFT + BITS)
    assert_eq!(U128::<128, 200>::new(1u128 << 100).unwrap().as_f32(), 2_f32.powi(-100));
    assert_eq!(U128::<128, 1100>::new(1u128 << 100).unwrap().as_f64(), 2_f64.powi(-1000));

    // Exact boundary between lsb_underflow preshift and large-right-shift zero branch:
    // 128-bit max valid preshift (>> 127) survives for MSB, truncates below MSB to +0.0,
    // and one shift further takes the zero branch (avoiding >> 128)
    assert_eq!(U128::<128, 276>::MAX.as_f32(), f32::from_bits(1));
    assert_eq!(U128::<128, 276>::new((1u128 << 127) - 1).unwrap().as_f32().to_bits(), 0.0f32.to_bits());
    assert_eq!(U128::<128, 277>::MAX.as_f32().to_bits(), 0.0f32.to_bits());
    assert_eq!(U128::<128, 1201>::MAX.as_f64(), f64::from_bits(1));
    assert_eq!(U128::<128, 1202>::MAX.as_f64().to_bits(), 0.0f64.to_bits());

    // Signed boundary: MIN (-2^(B-1)) survives one shift past MAX (2^(B-1) - 1)
    assert_eq!(I8::<8, 155>::MAX.as_f32(), f32::from_bits(1));
    assert_eq!(I8::<8, 156>::MIN.as_f32(), -f32::from_bits(1));
    assert_eq!(I8::<8, 156>::MAX.as_f32(), 0.0);
    assert_eq!(I8::<8, 157>::MIN.as_f32(), 0.0);
    assert_eq!(I128::<128, 1201>::MIN.as_f64(), -f64::from_bits(1));
    assert_eq!(I128::<128, 1201>::MAX.as_f64(), 0.0);
    assert_eq!(I128::<128, 1202>::MIN.as_f64(), 0.0);

    // Extreme i32::MAX shift (ensures MAX_SHIFT + BITS does not overflow)
    assert_eq!(U128::<128, { i32::MAX }>::MAX.as_f32().to_bits(), 0.0f32.to_bits());
    assert_eq!(I128::<128, { i32::MAX }>::MIN.as_f64().to_bits(), 0.0f64.to_bits());
    assert_eq!(I8::<0, { i32::MAX }>::ZERO.as_f32().to_bits(), 0.0f32.to_bits());
}

// Tests `from_f32` / `from_f64`, `from_f32_unchecked` / `from_f64_unchecked`, and
// `TryFrom<f32>` / `TryFrom<f64>` across typical values, exact/inexact bounds,
// zero-only types, overflowing bounds, and ±infinity.
#[test]
fn from_float() {
    // Typical values, fractional truncation toward zero, unchecked conversions, and TryFrom
    assert_eq!(I8::<8, 4>::from_f32(-2.5), Ok(I8::new(-40).unwrap()));
    assert_eq!(I8::<8, 4>::from_f32(1.99), Ok(I8::new(31).unwrap()));
    assert_eq!(I8::<8, 4>::from_f32(-1.99), Ok(I8::new(-31).unwrap()));
    assert_eq!(U16::<12, 4>::from_f64(1.25), Ok(U16::new(20).unwrap()));
    assert_eq!(unsafe { I8::<8, 4>::from_f32_unchecked(-2.5) }, I8::new(-40).unwrap());
    assert_eq!(unsafe { U16::<12, 4>::from_f64_unchecked(1.25) }, U16::new(20).unwrap());
    assert_eq!(Isize::<8, 2>::try_from(1.5f32), Ok(Isize::new(6).unwrap()));
    assert_eq!(Usize::<8, 2>::try_from(1.5f64), Ok(Usize::new(6).unwrap()));
    assert_eq!(Usize::<8, 2>::try_from(-0.1f32), Err(RangeError::TooSmall));

    // Exact bounds at the mantissa limit (exact_bounds = true):
    // unsigned (MANTISSA_DIGITS), signed FULL and !FULL (MANTISSA_DIGITS + 1)
    assert_eq!(U32::<24, 0>::from_f32(16_777_215.0), Ok(U32::MAX));
    assert_eq!(U32::<24, 0>::from_f32(16_777_216.0), Err(RangeError::TooLarge));
    assert_eq!(U32::<24, 0>::from_f32(-0.0), Ok(U32::ZERO));
    assert_eq!(I32::<25, 0>::from_f32(-16_777_216.0), Ok(I32::MIN));
    assert_eq!(I32::<25, 0>::from_f32(16_777_215.0), Ok(I32::MAX));
    assert_eq!(I32::<25, 0>::from_f32(16_777_216.0), Err(RangeError::TooLarge));
    assert_eq!(I32::<25, 0, false>::from_f32(-16_777_215.0), Ok(I32::MIN));
    assert_eq!(I32::<25, 0, false>::from_f32(-16_777_216.0), Err(RangeError::TooSmall));
    assert_eq!(U64::<53, 0>::from_f64(9_007_199_254_740_991.0), Ok(U64::MAX));
    assert_eq!(U64::<53, 0>::from_f64(9_007_199_254_740_992.0), Err(RangeError::TooLarge));
    assert_eq!(I64::<54, 0, false>::from_f64(-9_007_199_254_740_991.0), Ok(I64::MIN));
    assert_eq!(I64::<54, 0, false>::from_f64(-9_007_199_254_740_992.0), Err(RangeError::TooSmall));

    // Fractional overshoot past integer bound (must reject before truncating toward zero)
    assert_eq!(I8::<4, 0>::from_f32(7.5), Err(RangeError::TooLarge));
    assert_eq!(I8::<4, 0>::from_f32(-8.5), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, 0, false>::from_f32(-127.5), Err(RangeError::TooSmall));

    // Tiny values that underflow to 0 on division by lsb(SHIFT) (sign checked before scaling)
    assert_eq!(U8::<4, -100>::from_f32(-1e-30), Err(RangeError::TooSmall));
    assert_eq!(I8::<1, -127>::from_f32(1e-40), Err(RangeError::TooLarge));
    assert_eq!(I8::<1, -127>::from_f32(-1e-40), Ok(I8::ZERO));
    assert_eq!(I8::<1, -127>::from_f32(-2_f32.powi(127)), Ok(I8::MIN));
    assert_eq!(I8::<1, -127>::from_f32(-f32::MAX), Err(RangeError::TooSmall));

    // Exact ±F::MAX bounds (exact_bounds = true)
    assert_eq!(U32::<24, -104>::from_f32(f32::MAX), Ok(U32::MAX));
    assert_eq!(I64::<25, -104, false>::from_f32(f32::MIN), Ok(I64::MIN));
    assert_eq!(I64::<25, -104, false>::from_f32(f32::MAX), Ok(I64::MAX));
    assert_eq!(I64::<54, -971, false>::from_f64(f64::MIN), Ok(I64::MIN));
    assert_eq!(I64::<54, -971, false>::from_f64(f64::MAX), Ok(I64::MAX));

    // Exact subnormal / MAX_SHIFT bounds (exact_bounds = true)
    assert_eq!(U32::<24, MAX_F32_SHIFT>::from_f32(f32::from_bits((1 << 24) - 1)), Ok(U32::MAX));
    assert_eq!(U32::<24, MAX_F32_SHIFT>::from_f32(f32::from_bits(1 << 24)), Err(RangeError::TooLarge));
    assert_eq!(I16::<2, MAX_F32_SHIFT>::from_f32(-f32::from_bits(1)), Ok(I16::new(-1).unwrap()));
    assert_eq!(U64::<53, MAX_F64_SHIFT>::from_f64(f64::from_bits((1 << 53) - 1)), Ok(U64::MAX));
    assert_eq!(U64::<53, MAX_F64_SHIFT>::from_f64(f64::from_bits(1 << 53)), Err(RangeError::TooLarge));

    // Inexact / wide threshold (exact_bounds = false): rounded as_float(MAX) is exclusive,
    // while signed MIN is inclusive for FULL = true (exact power of two) and exclusive for !FULL
    assert_eq!(U32::<25, 0>::from_f32(2_f32.powi(25)), Err(RangeError::TooLarge));
    assert_eq!(U32::<25, 0>::from_f32(((1u32 << 25) - 2) as f32).unwrap().raw(), (1 << 25) - 2);
    assert_eq!(I32::<26, 0, true>::from_f32(-2_f32.powi(25)), Ok(I32::MIN));
    assert_eq!(I32::<26, 0, false>::from_f32(-2_f32.powi(25)), Err(RangeError::TooSmall));
    assert_eq!(
        I32::<26, 0, false>::from_f32(-(((1i32 << 25) - 2) as f32)).unwrap().raw(),
        -((1 << 25) - 2),
    );
    assert_eq!(I64::<55, 0, true>::from_f64(-2_f64.powi(54)), Ok(I64::MIN));
    assert_eq!(I64::<55, 0, false>::from_f64(-2_f64.powi(54)), Err(RangeError::TooSmall));
    assert_eq!(
        I64::<55, 0, false>::from_f64(-(((1i64 << 54) - 2) as f64)).unwrap().raw(),
        -((1 << 54) - 2),
    );

    // Wide primitive integers (tests primitive Num impls with exclusive power-of-two bounds)
    assert_eq!(i32::from_f32(-2_f32.powi(31)), Ok(i32::MIN));
    assert_eq!(i32::from_f32(2_f32.powi(31)), Err(RangeError::TooLarge));
    assert_eq!(i32::from_f32(2147483520.0), Ok(2147483520));
    assert_eq!(i64::from_f64(-2_f64.powi(63)), Ok(i64::MIN));
    assert_eq!(i64::from_f64(2_f64.powi(63)), Err(RangeError::TooLarge));
    assert_eq!(u128::from_f32(f32::MAX), Ok(0u128.wrapping_sub(1u128 << 104)));
    assert_eq!(u128::from_f64(2_f64.powi(128)), Err(RangeError::TooLarge));

    // Wide 128-bit preshift (U128<128, S >= 1>), 128-bit !FULL, and wide MAX_SHIFT bounds
    assert_eq!(U128::<128, 1>::from_f32(2_f32.powi(127)), Err(RangeError::TooLarge));
    assert_eq!(
        U128::<128, 1>::from_f32(f32::MAX * 0.5).unwrap().raw(),
        0u128.wrapping_sub(1u128 << 104),
    );
    assert_eq!(U128::<128, MAX_F32_SHIFT>::from_f32(2_f32.powi(-21)), Err(RangeError::TooLarge));
    assert_eq!(
        U128::<128, MAX_F32_SHIFT>::from_f32(f32::from_bits(2_f32.powi(-21).to_bits() - 1))
            .unwrap()
            .raw(),
        0u128.wrapping_sub(1u128 << 104),
    );
    assert_eq!(I128::<128, 0, false>::from_f32(-2_f32.powi(127)), Err(RangeError::TooSmall));
    assert_eq!(
        I128::<128, 0, false>::from_f32(f32::from_bits((-2_f32.powi(127)).to_bits() - 1))
            .unwrap()
            .raw(),
        i128::MIN + (1i128 << 103),
    );
    assert_eq!(U32::<25, MAX_F32_SHIFT>::from_f32(2_f32.powi(-124)), Err(RangeError::TooLarge));
    assert_eq!(
        U32::<25, MAX_F32_SHIFT>::from_f32(f32::from_bits(2_f32.powi(-124).to_bits() - 1))
            .unwrap()
            .raw(),
        (1 << 25) - 2,
    );
    assert_eq!(U64::<54, MAX_F64_SHIFT>::from_f64(2_f64.powi(-1020)), Err(RangeError::TooLarge));
    assert_eq!(
        U64::<54, MAX_F64_SHIFT>::from_f64(f64::from_bits(2_f64.powi(-1020).to_bits() - 1))
            .unwrap()
            .raw(),
        (1u64 << 54) - 2,
    );

    // Zero-only types (0-bit and 1-bit !FULL): min == max == 0.0; accepts -0.0, rejects ±tiny
    assert_eq!(I16::<0, -127>::from_f32(-0.0), Ok(I16::ZERO));
    assert_eq!(I16::<0, -127>::from_f32(-1e-40), Err(RangeError::TooSmall));
    assert_eq!(I16::<0, -127>::from_f32(1e-40), Err(RangeError::TooLarge));
    assert_eq!(I8::<1, 0, false>::from_f32(-0.0), Ok(I8::ZERO));
    assert_eq!(I8::<1, 0, false>::from_f32(-1e-40), Err(RangeError::TooSmall));
    assert_eq!(I8::<1, 0, false>::from_f32(1e-40), Err(RangeError::TooLarge));

    // Overflowing bounds (as_float(MIN/MAX) == ±inf): finite ±F::MAX accepted
    assert_eq!(I8::<8, -127>::from_f32(f32::MIN).unwrap().raw(), -1);
    assert_eq!(I8::<8, -127>::from_f32(f32::MAX).unwrap().raw(), 1);
    assert_eq!(U32::<25, -103>::from_f32(f32::MAX).unwrap().raw(), (1 << 25) - 2);
    assert_eq!(I32::<26, -103, false>::from_f32(f32::MIN).unwrap().raw(), -((1 << 25) - 2));
    assert_eq!(I128::<128, -1>::from_f32(f32::MIN).unwrap().raw(), i128::MIN + (1i128 << 103));
    assert_eq!(I8::<8, -1023>::from_f64(f64::MIN).unwrap().raw(), -1);
    assert_eq!(I8::<8, -1023>::from_f64(f64::MAX).unwrap().raw(), 1);

    // ±infinity returns TooSmall / TooLarge on normal, zero-only, and overflowing-bound types
    // (the overflowing cases verify `min.is_finite()` / `max.is_finite()` in the Equal arm)
    assert_eq!(I8::<8, 0>::from_f32(f32::NEG_INFINITY), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, 0>::from_f32(f32::INFINITY), Err(RangeError::TooLarge));
    assert_eq!(I16::<0, -127>::from_f32(f32::NEG_INFINITY), Err(RangeError::TooSmall));
    assert_eq!(I16::<0, -127>::from_f32(f32::INFINITY), Err(RangeError::TooLarge));
    assert_eq!(I8::<8, -127>::from_f32(f32::NEG_INFINITY), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, -127>::from_f32(f32::INFINITY), Err(RangeError::TooLarge));
    assert_eq!(I128::<128, -1>::from_f32(f32::NEG_INFINITY), Err(RangeError::TooSmall));
    assert_eq!(U128::<128, 0>::from_f32(f32::INFINITY), Err(RangeError::TooLarge));
    assert_eq!(I8::<8, -1023>::from_f64(f64::NEG_INFINITY), Err(RangeError::TooSmall));
    assert_eq!(I8::<8, -1023>::from_f64(f64::INFINITY), Err(RangeError::TooLarge));

    // NaN returns NotANumber (the `(false, false)` match arm)
    assert_eq!(I8::<8, 0>::from_f32(f32::NAN), Err(RangeError::NotANumber));
    assert_eq!(U64::<64, 0>::from_f64(f64::NAN), Err(RangeError::NotANumber));
}
