use core::cmp::Ordering;
use core::fmt::Debug;
use core::ops::{Add, Div, Mul, Shl, Shr, Sub};

use crate::{RangeError, float};

const fn max_u32(a: u32, b: u32) -> u32 {
    if a > b { a } else { b }
}

const fn fits(src_bits: u32, src_full: bool, dst_bits: u32, dst_full: bool) -> bool {
    dst_bits > src_bits || (dst_bits == src_bits && (dst_full || !src_full))
}

/// A fixed-point number, stored as type `Raw`,
/// where only the `BITS` least-significant bits may be nonzero.
/// The raw value is divided by `2.pow(SHIFT)` to obtain the logical value.
///
/// # Safety
///
/// Default methods on `Num` rely on the bit-width and range invariants for
/// `unsafe` unchecked conversions. Implementers must ensure:
/// - `BITS <= Raw::BITS`, and `FULL` is `true` whenever `!SIGNED`.
/// - `SIGNED`, `ZERO`, `MIN`, and `MAX` accurately match the representable raw
///   range for `(Raw, BITS, FULL)`: `[0, 2^BITS - 1]` when unsigned, or
///   `[-2^(BITS - 1) + !FULL, 2^(BITS - 1) - 1]` when signed (`[0, 0]` when `BITS == 0`).
/// - Every valid value of `Self` satisfies `Self::MIN.raw() <= self.raw() <= Self::MAX.raw()`.
/// - `new_unchecked`, `from_f32_unchecked`, and `from_f64_unchecked` return valid
///   values when their documented preconditions are upheld.
pub unsafe trait Num: Copy + Debug + Ord + Sized {
    /// The underlying ("raw") representation of this fixed-point number.
    /// Typically this is a primitive integer type, e.g. `i64`.
    type Raw: Num<Raw = Self::Raw>
        + Add<Output = Self::Raw>
        + Sub<Output = Self::Raw>
        + Mul<Output = Self::Raw>
        + Div<Output = Self::Raw>
        + Shl<u32, Output = Self::Raw>
        + Shr<u32, Output = Self::Raw>;
    /// `BITS` is the number of least-significant bits which are permitted to vary.
    /// The `Raw::BITS - BITS` high-order bits must be zero (for unsigned `Raw`) or the
    /// same as the high bit of the lower `BITS` bits (for signed `Raw`).
    const BITS: u32;
    /// `SHIFT` sets the scaling factor between the stored raw value (of type `Raw`)
    /// and the "logical" value which it represents.  The logical value of this
    /// fixed-point number is equal to the raw value divided by `2.pow(SHIFT)`.
    ///
    /// In other words, positive `SHIFT` means that the logical value consists of
    /// `BITS - SHIFT` integer bits followed by `SHIFT` fractional bits, and negative
    /// shift means that the logical value consists of `BITS - SHIFT` integer bits
    /// (of which the last `-SHIFT` bits are zero).
    const SHIFT: i32;
    /// Whether the full two's-complement range including `-2^(BITS - 1)` is allowed (signed types).
    /// When `false`, `MIN` is `-MAX` (1 greater than `-2^(BITS - 1)`). Always `true` for unsigned types.
    const FULL: bool;
    /// Zero, as represented in this fixed-point type.
    const ZERO: Self;
    /// Minimum possible value of this type.
    const MIN: Self;
    /// Maximum possible value of this type.
    const MAX: Self;
    /// Whether this type is signed. (If false, it's unsigned.)
    const SIGNED: bool;

    /// Interprets the provided raw value as a fixed-point number of type `Self`.
    ///
    /// It is almost always better to use `.new().unwrap()` instead of this function,
    /// so that an out-of-bounds value panics with a reasonable message instead of
    /// propagating undefined behavior.
    ///
    /// # Safety
    ///
    /// No bounds checking is performed; the caller must ensure that `raw` lies
    /// between `Self::MIN` and `Self::MAX`.
    unsafe fn new_unchecked(raw: Self::Raw) -> Self;

    /// Interprets the provided raw value as a fixed-point number of type `Self`,
    /// or returns a `RangeError` if it is too small or too large to represent
    /// a valid instance of `Self`.
    fn new(raw: Self::Raw) -> Result<Self, RangeError> {
        if raw < Self::MIN.raw() {
            Err(RangeError::TooSmall)
        } else if raw > Self::MAX.raw() {
            Err(RangeError::TooLarge)
        } else {
            Ok(unsafe { Self::new_unchecked(raw) })
        }
    }

    /// Returns the raw value which internally represents this fixed-point number.
    fn raw(self) -> Self::Raw;

    /// Returns the fixed-point number of type `Self` which has a logical value of `val`,
    /// or returns a [`RangeError`] if `val` is out of range or `NaN`.
    fn from_f32(val: f32) -> Result<Self, RangeError> {
        float::from_float(val)
    }

    /// Returns the fixed-point number of type `Self` which has a logical value of `val`,
    /// without bounds checking.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `val` is within the range of this fixed-point type,
    /// and that the quantity `val / 2_f32.powi(-SHIFT)` is finite.
    unsafe fn from_f32_unchecked(val: f32) -> Self {
        unsafe { float::from_float_unchecked(val) }
    }

    /// Returns the logical value of `Self` as `f32`, which may lose precision or overflow to infinity.
    fn as_f32(self) -> f32 {
        float::as_float(self)
    }

    /// Returns the logical value of `Self` as `f32`.
    ///
    /// Conversion is guaranteed to be exact. Therefore, this function requires
    /// `BITS <= 24 + SIGNED` (to prevent truncation),
    /// `-127 <= SHIFT <= 149` (to keep the LSB in range),
    /// and `BITS - !FULL - SHIFT <= 128` (to prevent overflow).
    ///
    /// For fixed-point numbers which do not meet these requirements, use `truncate()`
    /// to reduce the number of bits and `shr()` to adjust the shift as needed.
    fn into_f32(self) -> f32 {
        float::into_float(self)
    }

    /// Returns the fixed-point number of type `Self` which has a logical value of `val`,
    /// or returns a [`RangeError`] if `val` is out of range or `NaN`.
    fn from_f64(val: f64) -> Result<Self, RangeError> {
        float::from_float(val)
    }

    /// Returns the fixed-point number of type `Self` which has a logical value of `val`,
    /// without bounds checking.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `val` is within the range of this fixed-point type,
    /// and that the quantity `val / 2_f64.powi(-SHIFT)` is finite.
    unsafe fn from_f64_unchecked(val: f64) -> Self {
        unsafe { float::from_float_unchecked(val) }
    }

    /// Returns the logical value of `Self` as `f64`, which may lose precision or overflow to infinity.
    fn as_f64(self) -> f64 {
        float::as_float(self)
    }

    /// Returns the logical value of `Self` as `f64`.
    ///
    /// Conversion is guaranteed to be exact. Therefore, this function requires
    /// `BITS <= 53 + SIGNED` (to prevent truncation),
    /// `-1023 <= SHIFT <= 1074` (to keep the LSB in range),
    /// and `BITS - !FULL - SHIFT <= 1024` (to prevent overflow).
    ///
    /// For fixed-point numbers which do not meet these requirements, use `truncate()`
    /// to reduce the number of bits and `shr()` to adjust the shift as needed.
    fn into_f64(self) -> f64 {
        float::into_float(self)
    }

    /// Returns the fixed-point number of type `Self` with the exact same logical value as `val`
    /// (left-shifting if `Self::SHIFT > T::SHIFT`).
    ///
    /// This conversion never truncates: it fails to compile unless `Self::SHIFT >= T::SHIFT`
    /// and all values of `T` fit within `Self`. Converting signed to unsigned is not allowed.
    ///
    /// ```compile_fail
    /// use fp::*;
    /// let _: U8<8, 0> = U16::<12, 4>::MAX.into_fp();
    /// ```
    fn from_fp<T: Num>(val: T) -> Self
    where
        Self::Raw: TryFrom<T::Raw>,
    {
        let shift = const {
            assert!(
                !(T::SIGNED && !Self::SIGNED),
                "cannot convert signed fixed-point to unsigned"
            );
            assert!(
                Self::SHIFT >= T::SHIFT,
                "destination shift must be >= source shift"
            );
            let shift = (Self::SHIFT - T::SHIFT) as u32;
            let need_bits = T::BITS + shift + (!T::SIGNED && Self::SIGNED) as u32;
            assert!(
                fits(need_bits, T::SIGNED && T::FULL, Self::BITS, Self::FULL),
                "source fixed-point range does not fit in destination type"
            );
            shift
        };
        if T::BITS == 0 {
            Self::ZERO
        } else {
            let raw = Self::Raw::try_from(val.raw());
            unsafe { Self::new_unchecked(raw.unwrap_unchecked() << shift) }
        }
    }

    /// Returns the fixed-point number of type `T` with the exact same logical value as `self`
    /// (left-shifting if `T::SHIFT > Self::SHIFT`).
    ///
    /// This conversion never truncates: it fails to compile unless `T::SHIFT >= Self::SHIFT`
    /// and all values of `Self` fit within `T`. Converting signed to unsigned is not allowed.
    fn into_fp<T: Num<Raw: TryFrom<Self::Raw>>>(self) -> T {
        T::from_fp(self)
    }

    /// Returns the fixed-point number of type `Self` with the exact same logical value as `val`
    /// (left-shifting if `Self::SHIFT > T::SHIFT`), or returns a [`RangeError`] if the value
    /// does not fit within `Self`.
    ///
    /// This conversion never truncates: it fails to compile unless `Self::SHIFT >= T::SHIFT`.
    ///
    /// ```compile_fail
    /// use fp::*;
    /// let _ = U8::<4, 0>::try_from_fp(I16::<16, 4>::ZERO);
    /// ```
    fn try_from_fp<T: Num>(val: T) -> Result<Self, RangeError>
    where
        Self::Raw: TryFrom<T::Raw>,
    {
        let shift = const {
            assert!(
                Self::SHIFT >= T::SHIFT,
                "destination shift must be >= source shift"
            );
            (Self::SHIFT - T::SHIFT) as u32
        };
        if shift >= Self::BITS {
            return match val.raw().cmp(&T::Raw::ZERO) {
                Ordering::Less => Err(RangeError::TooSmall),
                Ordering::Equal => Ok(Self::ZERO),
                Ordering::Greater => Err(RangeError::TooLarge),
            };
        }
        let Ok(raw) = Self::Raw::try_from(val.raw()) else {
            return Err(if val.raw() < T::Raw::ZERO {
                RangeError::TooSmall
            } else {
                RangeError::TooLarge
            });
        };
        let lo = Self::MIN.raw() >> shift;
        let too_small = match raw.cmp(&lo) {
            Ordering::Less => true,
            Ordering::Equal => (lo << shift) != Self::MIN.raw(),
            Ordering::Greater => false,
        };
        let hi = Self::MAX.raw() >> shift;
        if too_small {
            Err(RangeError::TooSmall)
        } else if raw > hi {
            Err(RangeError::TooLarge)
        } else {
            Ok(unsafe { Self::new_unchecked(raw << shift) })
        }
    }

    /// Returns the fixed-point number of type `T` with the exact same logical value as `self`
    /// (left-shifting if `T::SHIFT > Self::SHIFT`), or returns a [`RangeError`] if the value
    /// does not fit within `T`.
    ///
    /// This conversion never truncates: it fails to compile unless `T::SHIFT >= Self::SHIFT`.
    fn try_into_fp<T: Num<Raw: TryFrom<Self::Raw>>>(self) -> Result<T, RangeError> {
        T::try_from_fp(self)
    }

    /// Sets the number of bits used to represent this value. The value is checked
    /// at runtime to ensure it is in range for the new number of bits. If successful,
    /// both the raw and logical values are unchanged.
    fn set_bits<T: Num<Raw = Self::Raw>>(self) -> Result<T, RangeError> {
        const {
            assert!(
                Self::SHIFT == T::SHIFT,
                "output shift must match input shift"
            );
        }
        T::new(self.raw())
    }

    /// Sets the number of bits used to represent this value without bounds checking.
    ///
    /// It is almost always better to call `.set_bits().unwrap()` instead, so that an
    /// out-of-bounds value panics with a reasonable message instead of propagating
    /// undefined behavior.
    ///
    /// # Safety
    ///
    /// No bounds checking is performed; the caller must ensure that the value fits
    /// within the new number of bits (`T::MIN`..=`T::MAX`).
    unsafe fn set_bits_unchecked<T: Num<Raw = Self::Raw>>(self) -> T {
        const {
            assert!(
                Self::SHIFT == T::SHIFT,
                "output shift must match input shift"
            );
        }
        unsafe { T::new_unchecked(self.raw()) }
    }

    /// Sets the number of bits used to represent this value, saturating in case of
    /// overflow.
    fn saturate<T: Num<Raw = Self::Raw>>(self) -> T {
        const {
            assert!(
                Self::SHIFT == T::SHIFT,
                "output shift must match input shift"
            );
        }
        unsafe { T::new_unchecked(self.raw().clamp(T::MIN.raw(), T::MAX.raw())) }
    }

    /// Shifts the logical value of this number left by N bits. (N may be negative
    /// for a right shift).  This is a type system operation only; the raw value
    /// is unchanged.  The logical value is multiplied by 2^N.
    fn shl<const N: i32, T: Num<Raw = Self::Raw>>(self) -> T {
        const {
            assert!(
                fits(Self::BITS, Self::FULL, T::BITS, T::FULL),
                "output type too narrow for shifted value"
            );
            assert!(
                T::SHIFT == Self::SHIFT - N,
                "output shift must equal Self::SHIFT - N"
            );
        }
        unsafe { T::new_unchecked(self.raw()) }
    }

    /// Shifts the logical value of this number right by N bits. (N may be negative
    /// for a left shift).  This is a type system operation only; the raw value
    /// is unchanged.  The logical value is divided by 2^N.
    fn shr<const N: i32, T: Num<Raw = Self::Raw>>(self) -> T {
        const {
            assert!(
                fits(Self::BITS, Self::FULL, T::BITS, T::FULL),
                "output type too narrow for shifted value"
            );
            assert!(
                T::SHIFT == Self::SHIFT + N,
                "output shift must equal Self::SHIFT + N"
            );
        }
        unsafe { T::new_unchecked(self.raw()) }
    }

    /// Truncates the N least-significant bits of this number by right-shifting
    /// the raw value by N bits and subtracting N from `SHIFT`. The logical value
    /// is unchanged, except for truncation of the N least-significant bits.
    fn truncate<const N: u32, T: Num<Raw = Self::Raw>>(self) -> T {
        const {
            assert!(N < Self::Raw::BITS, "shift count out of range for raw type");
            // Arithmetic right shift of negative numbers rounds toward -inf and converges to -1.
            let out_bits = max_u32(Self::BITS.saturating_sub(N), (Self::SIGNED && N > 0) as u32);
            let out_full = Self::FULL || N > 0;
            assert!(
                fits(out_bits, out_full, T::BITS, T::FULL),
                "output type too narrow for truncated value"
            );
            assert!(
                T::SHIFT == Self::SHIFT - N as i32,
                "output shift must equal Self::SHIFT - N"
            );
        }
        unsafe { T::new_unchecked(self.raw() >> N) }
    }

    /// Adds `self` and `other`, verifying at compile time that `Output` has matching `SHIFT`
    /// and enough bits to hold the sum without overflow.
    fn add<Other: Num, Output: Num>(self, other: Other) -> Output
    where
        Output::Raw: TryFrom<Self::Raw> + TryFrom<Other::Raw>,
    {
        const {
            assert!(
                Output::SIGNED || (!Self::SIGNED && !Other::SIGNED),
                "output of addition with signed operand must be signed"
            );
            assert!(
                Output::SHIFT == Self::SHIFT && Output::SHIFT == Other::SHIFT,
                "operands and output must have the same shift"
            );
            let b0 = Self::BITS + (!Self::SIGNED && Output::SIGNED) as u32;
            let b1 = Other::BITS + (!Other::SIGNED && Output::SIGNED) as u32;
            let out_bits = max_u32(b0, b1) + 1;
            let out_full = b0 == b1 && Self::SIGNED && Self::FULL && Other::SIGNED && Other::FULL;
            assert!(
                fits(out_bits, out_full, Output::BITS, Output::FULL),
                "output type too narrow for sum"
            );
        }
        unsafe {
            let a = Output::Raw::try_from(self.raw()).unwrap_unchecked();
            let b = Output::Raw::try_from(other.raw()).unwrap_unchecked();
            Output::new_unchecked(a + b)
        }
    }

    /// Subtracts `other` from `self`, verifying at compile time that `Output` has matching `SHIFT`
    /// and enough bits to hold the difference without overflow.
    fn sub<Other: Num, Output: Num>(self, other: Other) -> Output
    where
        Output::Raw: TryFrom<Self::Raw> + TryFrom<Other::Raw>,
    {
        const {
            assert!(Output::SIGNED, "output of subtraction must be signed");
            assert!(
                Output::SHIFT == Self::SHIFT && Output::SHIFT == Other::SHIFT,
                "operands and output must have the same shift"
            );
            let b0 = Self::BITS + (!Self::SIGNED && Other::SIGNED) as u32;
            let b1 = Other::BITS + (Self::SIGNED && !Other::SIGNED) as u32;
            let out_bits = max_u32(b0, b1) + 1;
            assert!(
                fits(out_bits, false, Output::BITS, Output::FULL),
                "output type too narrow for difference"
            );
        }
        unsafe {
            let a = Output::Raw::try_from(self.raw()).unwrap_unchecked();
            let b = Output::Raw::try_from(other.raw()).unwrap_unchecked();
            Output::new_unchecked(a - b)
        }
    }

    /// Negates `self`, verifying at compile time that `Output` has matching `SHIFT`
    /// and enough bits to hold the negated value without overflow.
    fn neg<Output: Num>(self) -> Output
    where
        Output::Raw: TryFrom<Self::Raw>,
    {
        const {
            assert!(Output::SIGNED, "output of negation must be signed");
            assert!(
                Output::SHIFT == Self::SHIFT,
                "output shift must match input shift"
            );
            let out_bits = Self::BITS + Self::FULL as u32;
            assert!(
                fits(out_bits, false, Output::BITS, Output::FULL),
                "output type too narrow for negation"
            );
        }
        unsafe {
            let a = Output::Raw::try_from(self.raw()).unwrap_unchecked();
            Output::new_unchecked(Output::Raw::ZERO - a)
        }
    }

    /// Multiplies `self` by `other`, verifying at compile time that `Output` has
    /// `SHIFT = Self::SHIFT + Other::SHIFT` and enough bits to hold the product without overflow.
    fn mul<Other: Num, Output: Num>(self, other: Other) -> Output
    where
        Output::Raw: TryFrom<Self::Raw> + TryFrom<Other::Raw>,
    {
        const {
            assert!(
                Output::SIGNED || (!Self::SIGNED && !Other::SIGNED),
                "output of multiplication with signed operand must be signed"
            );
            assert!(
                Output::SHIFT == Self::SHIFT + Other::SHIFT,
                "output shift must equal Self::SHIFT + Other::SHIFT"
            );
            let extra_sign = (!Self::SIGNED && !Other::SIGNED && Output::SIGNED) as u32;
            let save_bit = (Self::SIGNED && Other::SIGNED && !(Self::FULL && Other::FULL)) as u32;
            let out_bits = (Self::BITS + Other::BITS + extra_sign).saturating_sub(save_bit);
            assert!(
                fits(out_bits, false, Output::BITS, Output::FULL),
                "output type too narrow for product"
            );
        }
        if Self::BITS == 0 || Other::BITS == 0 {
            return Output::ZERO;
        }
        unsafe {
            let a = Output::Raw::try_from(self.raw()).unwrap_unchecked();
            let b = Output::Raw::try_from(other.raw()).unwrap_unchecked();
            Output::new_unchecked(a * b)
        }
    }

    /// Divides `self` by `other` (truncating toward zero; panics on divide by zero), verifying
    /// at compile time that `Output` has `SHIFT = Self::SHIFT - Other::SHIFT` and enough bits
    /// to hold the quotient without overflow.
    fn div<Other: Num, Output: Num>(self, other: Other) -> Output
    where
        Output::Raw: TryFrom<Self::Raw> + TryFrom<Other::Raw>,
    {
        let (other_fits, can_hit_min_neg1) = const {
            assert!(
                Output::SIGNED || (!Self::SIGNED && !Other::SIGNED),
                "output of division with signed operand must be signed"
            );
            assert!(
                Output::SHIFT == Self::SHIFT - Other::SHIFT,
                "output shift must equal Self::SHIFT - Other::SHIFT"
            );
            let extra = ((!Self::SIGNED && Output::SIGNED) || (Other::SIGNED && Self::FULL)) as u32;
            let out_bits = Self::BITS + extra;
            let out_full = Self::SIGNED && !Other::SIGNED && Self::FULL;
            assert!(
                fits(out_bits, out_full, Output::BITS, Output::FULL),
                "output type too narrow for quotient"
            );
            let other_fits = Other::BITS == 0
                || Other::BITS + (!Other::SIGNED && Output::SIGNED) as u32 <= Output::Raw::BITS;
            let can_hit_min_neg1 = Self::SIGNED
                && Self::FULL
                && !Other::SIGNED
                && Self::BITS == Output::Raw::BITS
                && Other::BITS >= Output::Raw::BITS;
            (other_fits, can_hit_min_neg1)
        };
        let a = unsafe { Output::Raw::try_from(self.raw()).unwrap_unchecked() };
        if other_fits {
            let b = unsafe { Output::Raw::try_from(other.raw()).unwrap_unchecked() };
            return unsafe { Output::new_unchecked(a / b) };
        }
        match Output::Raw::try_from(other.raw()) {
            Ok(b) => unsafe { Output::new_unchecked(a / b) },
            Err(_) => {
                // Only non-zero case when |other| overflows Output::Raw:
                // signed MIN (-2^(W-1)) divided by unsigned +2^(W-1) == -1.
                if can_hit_min_neg1 && a == Output::Raw::MIN {
                    let one = Other::Raw::MAX >> (Other::Raw::BITS - 1);
                    if Output::Raw::try_from(other.raw() - one).is_ok() {
                        return unsafe {
                            Output::new_unchecked(Output::Raw::MIN >> (Output::Raw::BITS - 1))
                        };
                    }
                }
                Output::ZERO
            }
        }
    }
}
