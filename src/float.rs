use core::cmp::Ordering;
use core::ops::{Div, Mul, Neg, Shl};

use crate::{Num, RangeError};

pub(crate) trait Float:
    Copy + PartialOrd + Neg<Output = Self> + Mul<Output = Self> + Div<Output = Self>
{
    type Bits: From<u32> + Shl<u32, Output = Self::Bits>;

    const MANTISSA_DIGITS: u32;
    const MIN_EXP: i32;
    const MAX_EXP: i32;
    const MIN_SHIFT: i32 = 1 - Self::MAX_EXP;
    const MAX_SHIFT: i32 = Self::MANTISSA_DIGITS as i32 - Self::MIN_EXP;
    const ZERO: Self;
    const INFINITY: Self;

    fn from_bits(bits: Self::Bits) -> Self;
    fn is_finite(self) -> bool;
    fn from_raw<N: Num<Raw = N>>(val: N) -> Self;
    unsafe fn to_raw_unchecked<N: Num<Raw = N>>(self) -> N;

    /// Returns `2.powi(-shift)` when `MIN_SHIFT <= shift <= MAX_SHIFT`,
    /// infinity for `shift < MIN_SHIFT`, and 0 for `shift > MAX_SHIFT`.
    #[inline]
    fn lsb(shift: i32) -> Self {
        // On some architectures, powi() rounds subnormal numbers to zero,
        // so we construct the raw float manually.
        if shift < Self::MIN_SHIFT {
            Self::INFINITY
        } else if shift < -Self::MIN_EXP {
            // normal float
            let exp = (2 - Self::MIN_EXP - shift) as u32;
            Self::from_bits(Self::Bits::from(exp) << (Self::MANTISSA_DIGITS - 1))
        } else if shift <= Self::MAX_SHIFT {
            // subnormal float
            Self::from_bits(Self::Bits::from(1) << (Self::MAX_SHIFT - shift) as u32)
        } else {
            Self::ZERO
        }
    }
}

impl Float for f32 {
    type Bits = u32;

    const MANTISSA_DIGITS: u32 = f32::MANTISSA_DIGITS;
    const MIN_EXP: i32 = f32::MIN_EXP;
    const MAX_EXP: i32 = f32::MAX_EXP;
    const ZERO: Self = 0.0;
    const INFINITY: Self = f32::INFINITY;

    #[inline]
    fn from_bits(bits: Self::Bits) -> Self {
        f32::from_bits(bits)
    }
    #[inline]
    fn is_finite(self) -> bool {
        f32::is_finite(self)
    }
    fn from_raw<N: Num<Raw = N>>(val: N) -> Self {
        val.as_f32()
    }
    unsafe fn to_raw_unchecked<N: Num<Raw = N>>(self) -> N {
        unsafe { N::from_f32_unchecked(self) }
    }
}

impl Float for f64 {
    type Bits = u64;

    const MANTISSA_DIGITS: u32 = f64::MANTISSA_DIGITS;
    const MIN_EXP: i32 = f64::MIN_EXP;
    const MAX_EXP: i32 = f64::MAX_EXP;
    const ZERO: Self = 0.0;
    const INFINITY: Self = f64::INFINITY;

    #[inline]
    fn from_bits(bits: Self::Bits) -> Self {
        f64::from_bits(bits)
    }
    #[inline]
    fn is_finite(self) -> bool {
        f64::is_finite(self)
    }
    fn from_raw<N: Num<Raw = N>>(val: N) -> Self {
        val.as_f64()
    }
    unsafe fn to_raw_unchecked<N: Num<Raw = N>>(self) -> N {
        unsafe { N::from_f64_unchecked(self) }
    }
}

pub(crate) fn into_float<N: Num, F: Float>(val: N) -> F {
    // Return value is exact. Zero rounding error.
    const {
        assert!(
            N::BITS <= F::MANTISSA_DIGITS + N::SIGNED as u32,
            "number could be truncated in float"
        );
        assert!(N::SHIFT <= F::MAX_SHIFT, "number could underflow float");
        assert!(
            N::SHIFT >= F::MIN_SHIFT + N::BITS as i32 - !N::FULL as i32 - 1,
            "number could overflow float"
        );
    }
    if N::SHIFT >= F::MIN_SHIFT {
        F::from_raw(val.raw()) * F::lsb(N::SHIFT)
    } else {
        F::ZERO
    }
}

pub(crate) fn as_float<N: Num, F: Float>(val: N) -> F {
    // Return value is accurate (in the IEEE-754 "nearest value" sense) except:
    // 1. f32 from U128<B = 128, S >= 1>: one LSB is truncated from the input.
    // 2. N::SHIFT > F::MAX_SHIFT: the output is truncated rather than rounded.

    // All of the following logic on consts is optimized out at compile time.
    // We are left with only a right shift (sometimes), an int-to-float
    // conversion, and multiplication by a constant float.

    if N::SHIFT < F::MIN_SHIFT {
        // Large left shift: one LSB of N exceeds F::MAX.
        match val.raw().cmp(&N::Raw::ZERO) {
            Ordering::Less => -F::INFINITY,
            Ordering::Equal => F::ZERO,
            Ordering::Greater => F::INFINITY,
        }
    } else if N::SHIFT < F::MAX_SHIFT + N::BITS as i32 {
        // Medium shift: computed as `F::from_raw(val.raw()) * F::lsb(N::SHIFT)`,
        // except that we add a "preshift" (known at compile time) if the first
        // term could overflow or the second term could underflow.
        let raw_overflow = N::BITS as i32 - N::SIGNED as i32 + F::MIN_SHIFT;
        let lsb_underflow = N::SHIFT - F::MAX_SHIFT;
        let preshift = raw_overflow.max(lsb_underflow).min(N::SHIFT).max(0);
        F::from_raw(val.raw() >> preshift as u32) * F::lsb(N::SHIFT - preshift)
    } else {
        // Large right shift: all values of N round to zero.
        F::ZERO
    }
}

pub(crate) unsafe fn from_float_unchecked<N: Num, F: Float>(val: F) -> N {
    const {
        assert!(
            N::SHIFT >= F::MIN_SHIFT && N::SHIFT <= F::MAX_SHIFT,
            "shift out of float range"
        );
    }
    unsafe { N::new_unchecked(F::to_raw_unchecked::<N::Raw>(val / F::lsb(N::SHIFT))) }
}

pub(crate) fn try_from_float<N: Num, F: Float>(val: F) -> Result<N, RangeError> {
    let exact_bounds = N::BITS <= F::MANTISSA_DIGITS + N::SIGNED as u32;

    let min = as_float(N::MIN);
    let min_ok = match val.partial_cmp(&min) {
        Some(Ordering::Greater) => true,
        Some(Ordering::Equal) => (N::FULL || exact_bounds) && min.is_finite(),
        _ => false,
    };

    let max = as_float(N::MAX);
    let max_ok = match val.partial_cmp(&max) {
        Some(Ordering::Less) => true,
        Some(Ordering::Equal) => exact_bounds && max.is_finite(),
        _ => false,
    };

    match (min_ok, max_ok) {
        (true, true) => Ok(unsafe { from_float_unchecked(val) }),
        (false, true) => Err(RangeError::TooSmall),
        (true, false) => Err(RangeError::TooLarge),
        (false, false) => Err(RangeError::NotANumber),
    }
}
