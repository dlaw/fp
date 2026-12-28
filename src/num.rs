use core::cmp::Ordering;
use core::fmt::Debug;
use core::ops::{Add, Div, Mul, Shl, Shr, Sub};

use crate::RangeError;
use crate::layout::Layout;

/// A fixed-point number, stored as type `Raw`, where only the `BITS`
/// least-significant bits may be nonzero. The raw value is divided by
/// `2.pow(SHIFT)` to obtain the logical value.
///
/// # Safety
///
/// Default methods on `Num` rely on the bit-width and range invariants for
/// `unsafe` unchecked conversions. Implementers must ensure:
/// - `BITS <= Raw::BITS`, and `FULL` is `true` whenever `!SIGNED`.
/// - `SIGNED`, `ZERO`, `MIN`, and `MAX` accurately match the representable raw
///   range for `(Raw, BITS, FULL)`: `[0, 2^BITS - 1]` when unsigned, or
///   `[-2^(BITS - 1) + !FULL, 2^(BITS - 1) - 1]` when signed (`[0, 0]` when
///   `BITS == 0`).
/// - Every valid value of `Self` satisfies
///   `Self::MIN.raw() <= self.raw() <= Self::MAX.raw()`.
/// - `new_unchecked`, `from_f32_unchecked`, and `from_f64_unchecked` return
///   valid values when their documented preconditions are upheld.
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
    /// `BITS` is the number of least-significant bits which are permitted to
    /// vary. The `Raw::BITS - BITS` high-order bits must be zero (for unsigned
    /// `Raw`) or the same as the high bit of the lower `BITS` bits (for signed
    /// `Raw`).
    const BITS: u32;
    /// `SHIFT` sets the scaling factor between the stored raw value (of type
    /// `Raw`) and the "logical" value which it represents. The logical value of
    /// this fixed-point number is equal to the raw value divided by
    /// `2.pow(SHIFT)`.
    ///
    /// In other words, positive `SHIFT` means that the logical value consists
    /// of `BITS - SHIFT` integer bits followed by `SHIFT` fractional bits, and
    /// negative shift means that the logical value consists of `BITS - SHIFT`
    /// integer bits (of which the last `-SHIFT` bits are zero).
    const SHIFT: i32;
    /// Whether the full two's-complement range including `-2^(BITS - 1)` is
    /// allowed (signed types). When `false`, `MIN` is `-MAX` (1 greater than
    /// `-2^(BITS - 1)`). Always `true` for unsigned types.
    const FULL: bool;
    /// Zero, as represented in this fixed-point type.
    const ZERO: Self;
    /// Minimum possible value of this type.
    const MIN: Self;
    /// Maximum possible value of this type.
    const MAX: Self;
    /// Whether this type is signed. (If false, it's unsigned.)
    const SIGNED: bool;

    /// Interprets the provided raw value as a fixed-point number of type
    /// `Self`.
    ///
    /// It is almost always better to use `.new().unwrap()` instead of this
    /// function, so that an out-of-bounds value panics with a reasonable
    /// message instead of propagating undefined behavior.
    ///
    /// # Safety
    ///
    /// No bounds checking is performed; the caller must ensure that `raw` lies
    /// between `Self::MIN` and `Self::MAX`.
    unsafe fn new_unchecked(raw: Self::Raw) -> Self;

    /// Interprets the provided raw value as a fixed-point number of type
    /// `Self`, or returns a `RangeError` if it is too small or too large to
    /// represent a valid instance of `Self`.
    fn new(raw: Self::Raw) -> Result<Self, RangeError> {
        if raw < Self::MIN.raw() {
            Err(RangeError::TooSmall)
        } else if raw > Self::MAX.raw() {
            Err(RangeError::TooLarge)
        } else {
            Ok(unsafe { Self::new_unchecked(raw) })
        }
    }

    /// Returns the raw value which internally represents this fixed-point
    /// number.
    fn raw(self) -> Self::Raw;

    /// Returns the fixed-point number of type `Self` which has a logical value
    /// of `val`, or returns a [`RangeError`] if `val` is out of range or `NaN`.
    /// Requires `-127 <= SHIFT <= 149`.
    fn try_from_f32(val: f32) -> Result<Self, RangeError> {
        crate::float::try_from_float(val)
    }

    /// Returns the fixed-point number of type `Self` which has a logical value
    /// of `val`, without bounds checking. Requires `-127 <= SHIFT <= 149`.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `val` is within the range of this
    /// fixed-point type.
    unsafe fn from_f32_unchecked(val: f32) -> Self {
        unsafe { crate::float::from_float_unchecked(val) }
    }

    /// Returns the logical value of `Self` as `f32`, which may lose precision
    /// or overflow to infinity. The result is the closest float to the input
    /// value, except that subnormal floats may truncate instead of rounding,
    /// and U128 using all 128 bits may zero the LSB prior to conversion.
    fn as_f32(self) -> f32 {
        crate::float::as_float(self)
    }

    /// Returns the logical value of `Self` as `f32`.
    ///
    /// Conversion is guaranteed to be exact. Therefore, this function requires
    /// `BITS - SIGNED <= 24` (to prevent truncation), `SHIFT <= 149` (to keep
    /// the LSB in range), and `BITS - !FULL - SHIFT <= 128` (to prevent
    /// overflow).
    ///
    /// For fixed-point numbers which do not meet these requirements, use
    /// `truncate()` to reduce the number of bits and `shr()` to adjust the
    /// shift as needed.
    fn into_f32(self) -> f32 {
        crate::float::into_float(self)
    }

    /// Returns the fixed-point number of type `Self` which has a logical value
    /// of `val`, or returns a [`RangeError`] if `val` is out of range or `NaN`.
    /// Requires `-1023 <= SHIFT <= 1074`.
    fn try_from_f64(val: f64) -> Result<Self, RangeError> {
        crate::float::try_from_float(val)
    }

    /// Returns the fixed-point number of type `Self` which has a logical value
    /// of `val`, without bounds checking. Requires `-1023 <= SHIFT <= 1074`.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `val` is within the range of this
    /// fixed-point type.
    unsafe fn from_f64_unchecked(val: f64) -> Self {
        unsafe { crate::float::from_float_unchecked(val) }
    }

    /// Returns the logical value of `Self` as `f64`, which may lose precision
    /// or overflow to infinity. The result is the closest float to the input
    /// value, except that subnormal floats may truncate instead of rounding.
    fn as_f64(self) -> f64 {
        crate::float::as_float(self)
    }

    /// Returns the logical value of `Self` as `f64`.
    ///
    /// Conversion is guaranteed to be exact. Therefore, this function requires
    /// `BITS - SIGNED <= 53` (to prevent truncation), `SHIFT <= 1074` (to keep
    /// the LSB in range), and `BITS - !FULL - SHIFT <= 1024` (to prevent
    /// overflow).
    ///
    /// For fixed-point numbers which do not meet these requirements, use
    /// `truncate()` to reduce the number of bits and `shr()` to adjust the
    /// shift as needed.
    fn into_f64(self) -> f64 {
        crate::float::into_float(self)
    }

    /// Returns the fixed-point number of type `Self` with the exact same
    /// logical value as `val` (left-shifting if `Self::SHIFT > T::SHIFT`).
    ///
    /// This conversion never truncates: it fails to compile unless
    /// `Self::SHIFT >= T::SHIFT` and all values of `T` fit within `Self`.
    /// Converting signed to unsigned is not allowed.
    ///
    /// ```compile_fail
    /// use fp::*;
    /// let _: U8<8, 0> = U16::<12, 4>::MAX.into_fp();
    /// ```
    fn from_fp<T: Num<Raw: TryInto<Self::Raw>>>(val: T) -> Self {
        let shift = const {
            let src = Layout::of::<T>();
            let dst = Layout::of::<Self>();
            let shift = src.shift_to(dst);
            src.raw_shl(shift).assert_fits(dst);
            shift
        };
        if T::BITS == 0 {
            Self::ZERO
        } else {
            let raw = val.raw().try_into();
            unsafe { Self::new_unchecked(raw.unwrap_unchecked() << shift) }
        }
    }

    /// Returns the fixed-point number of type `T` with the exact same logical
    /// value as `self` (left-shifting if `T::SHIFT > Self::SHIFT`).
    ///
    /// This conversion never truncates: it fails to compile unless
    /// `T::SHIFT >= Self::SHIFT` and all values of `Self` fit within `T`.
    /// Converting signed to unsigned is not allowed.
    fn into_fp<T: Num>(self) -> T
    where
        Self::Raw: TryInto<T::Raw>,
    {
        T::from_fp(self)
    }

    /// Returns the fixed-point number of type `Self` with the exact same
    /// logical value as `val` (left-shifting if `Self::SHIFT > T::SHIFT`), or
    /// returns a [`RangeError`] if the value does not fit within `Self`.
    ///
    /// This conversion never truncates: it fails to compile unless
    /// `Self::SHIFT >= T::SHIFT`.
    ///
    /// ```compile_fail
    /// use fp::*;
    /// let _ = U8::<4, 0>::try_from_fp(I16::<16, 4>::ZERO);
    /// ```
    fn try_from_fp<T: Num<Raw: TryInto<Self::Raw>>>(val: T) -> Result<Self, RangeError> {
        let shift = const { Layout::of::<T>().shift_to(Layout::of::<Self>()) };
        if shift >= Self::BITS {
            return match val.raw().cmp(&T::Raw::ZERO) {
                Ordering::Less => Err(RangeError::TooSmall),
                Ordering::Equal => Ok(Self::ZERO),
                Ordering::Greater => Err(RangeError::TooLarge),
            };
        }
        let Ok(raw) = val.raw().try_into() else {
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

    /// Returns the fixed-point number of type `T` with the exact same logical
    /// value as `self` (left-shifting if `T::SHIFT > Self::SHIFT`), or returns
    /// a [`RangeError`] if the value does not fit within `T`.
    ///
    /// This conversion never truncates: it fails to compile unless
    /// `T::SHIFT >= Self::SHIFT`.
    fn try_into_fp<T: Num>(self) -> Result<T, RangeError>
    where
        Self::Raw: TryInto<T::Raw>,
    {
        T::try_from_fp(self)
    }

    /// Sets the number of bits used to represent this value. The value is
    /// checked at runtime to ensure it is in range for the new number of bits.
    /// If successful, both the raw and logical values are unchanged.
    fn set_bits<T: Num>(self) -> Result<T, RangeError>
    where
        Self::Raw: TryInto<T::Raw>,
    {
        const { Layout::of::<Self>().assert_same_shift(Layout::of::<T>()) };
        match self.raw().try_into() {
            Ok(raw) => T::new(raw),
            Err(_) if self.raw() < Self::Raw::ZERO => Err(RangeError::TooSmall),
            Err(_) => Err(RangeError::TooLarge),
        }
    }

    /// Sets the number of bits used to represent this value without bounds
    /// checking.
    ///
    /// It is almost always better to call `.set_bits().unwrap()` instead, so
    /// that an out-of-bounds value panics with a reasonable message instead of
    /// propagating undefined behavior.
    ///
    /// # Safety
    ///
    /// No bounds checking is performed; the caller must ensure that the value
    /// fits within the new number of bits (`T::MIN`..=`T::MAX`).
    unsafe fn set_bits_unchecked<T: Num>(self) -> T
    where
        Self::Raw: TryInto<T::Raw>,
    {
        const { Layout::of::<Self>().assert_same_shift(Layout::of::<T>()) };
        unsafe { T::new_unchecked(self.raw().try_into().unwrap_unchecked()) }
    }

    /// Sets the number of bits used to represent this value, saturating in case
    /// of overflow.
    fn saturate<T: Num>(self) -> T
    where
        Self::Raw: TryInto<T::Raw>,
    {
        const { Layout::of::<Self>().assert_same_shift(Layout::of::<T>()) };
        match self.raw().try_into() {
            Ok(raw) => unsafe { T::new_unchecked(raw.clamp(T::MIN.raw(), T::MAX.raw())) },
            Err(_) if self.raw() < Self::Raw::ZERO => T::MIN,
            Err(_) => T::MAX,
        }
    }

    /// Shifts the logical value of this number left by N bits. (N may be
    /// negative for a right shift). This is a type system operation only; the
    /// raw value is unchanged. The logical value is multiplied by 2^N.
    fn shl<const N: i32, T: Num>(self) -> T
    where
        Self::Raw: TryInto<T::Raw>,
    {
        const {
            Layout::of::<Self>()
                .with_shift(Self::SHIFT - N)
                .assert_fits(Layout::of::<T>())
        };
        unsafe { T::new_unchecked(self.raw().try_into().unwrap_unchecked()) }
    }

    /// Shifts the logical value of this number right by N bits. (N may be
    /// negative for a left shift). This is a type system operation only; the
    /// raw value is unchanged. The logical value is divided by 2^N.
    fn shr<const N: i32, T: Num>(self) -> T
    where
        Self::Raw: TryInto<T::Raw>,
    {
        const {
            Layout::of::<Self>()
                .with_shift(Self::SHIFT + N)
                .assert_fits(Layout::of::<T>())
        };
        unsafe { T::new_unchecked(self.raw().try_into().unwrap_unchecked()) }
    }

    /// Truncates the N least-significant bits of this number by right-shifting
    /// the raw value by N bits and subtracting N from `SHIFT`. The logical
    /// value is unchanged, except for truncation of the N least-significant
    /// bits.
    fn truncate<const N: u32, T: Num>(self) -> T
    where
        Self::Raw: TryInto<T::Raw>,
    {
        const {
            assert!(N < Self::Raw::BITS, "shift count out of range for raw type");
            Layout::of::<Self>()
                .truncate(N)
                .assert_fits(Layout::of::<T>());
        }
        unsafe { T::new_unchecked((self.raw() >> N).try_into().unwrap_unchecked()) }
    }

    /// Adds `self` and `other`, verifying at compile time that `Output` has
    /// matching `SHIFT` and enough bits to hold the sum without overflow.
    fn add<Other: Num, Output: Num>(self, other: Other) -> Output
    where
        Self::Raw: TryInto<Output::Raw>,
        Other::Raw: TryInto<Output::Raw>,
    {
        const {
            Layout::of::<Self>()
                .add(Layout::of::<Other>())
                .assert_fits(Layout::of::<Output>());
        }
        unsafe {
            let a = self.raw().try_into().unwrap_unchecked();
            let b = other.raw().try_into().unwrap_unchecked();
            Output::new_unchecked(a + b)
        }
    }

    /// Subtracts `other` from `self`, verifying at compile time that `Output`
    /// has matching `SHIFT` and enough bits to hold the difference without
    /// overflow.
    fn sub<Other: Num, Output: Num>(self, other: Other) -> Output
    where
        Self::Raw: TryInto<Output::Raw>,
        Other::Raw: TryInto<Output::Raw>,
    {
        const {
            Layout::of::<Self>()
                .sub(Layout::of::<Other>())
                .assert_fits(Layout::of::<Output>());
        }
        unsafe {
            let a = self.raw().try_into().unwrap_unchecked();
            let b = other.raw().try_into().unwrap_unchecked();
            Output::new_unchecked(a - b)
        }
    }

    /// Negates `self`, verifying at compile time that `Output` has matching
    /// `SHIFT` and enough bits to hold the negated value without overflow.
    fn neg<Output: Num>(self) -> Output
    where
        Self::Raw: TryInto<Output::Raw>,
    {
        const {
            Layout::of::<Self>()
                .neg()
                .assert_fits(Layout::of::<Output>())
        };
        unsafe {
            let a = self.raw().try_into().unwrap_unchecked();
            Output::new_unchecked(Output::Raw::ZERO - a)
        }
    }

    /// Multiplies `self` by `other`, verifying at compile time that `Output`
    /// has `SHIFT = Self::SHIFT + Other::SHIFT` and enough bits to hold the
    /// product without overflow.
    fn mul<Other: Num, Output: Num>(self, other: Other) -> Output
    where
        Self::Raw: TryInto<Output::Raw>,
        Other::Raw: TryInto<Output::Raw>,
    {
        const {
            Layout::of::<Self>()
                .mul(Layout::of::<Other>())
                .assert_fits(Layout::of::<Output>());
        }
        if Self::BITS == 0 || Other::BITS == 0 {
            return Output::ZERO;
        }
        unsafe {
            let a = self.raw().try_into().unwrap_unchecked();
            let b = other.raw().try_into().unwrap_unchecked();
            Output::new_unchecked(a * b)
        }
    }

    /// Divides `self` by `other` (truncating toward zero; panics on divide by
    /// zero), verifying at compile time that `Output` has
    /// `SHIFT = Self::SHIFT - Other::SHIFT` and enough bits to hold the
    /// quotient without overflow.
    fn div<Other: Num, Output: Num>(self, other: Other) -> Output
    where
        Self::Raw: TryInto<Output::Raw>,
        Other::Raw: TryInto<Output::Raw>,
    {
        let (other_fits, can_hit_min_neg1) = const {
            let (a, b, raw) = (
                Layout::of::<Self>(),
                Layout::of::<Other>(),
                Layout::of::<Output::Raw>(),
            );
            a.div(b).assert_fits(Layout::of::<Output>());
            (b.fits_bits(raw), a.can_hit_min_neg1(b, raw))
        };
        let a = unsafe { self.raw().try_into().unwrap_unchecked() };
        if other_fits {
            let b = unsafe { other.raw().try_into().unwrap_unchecked() };
            return unsafe { Output::new_unchecked(a / b) };
        }
        match other.raw().try_into() {
            Ok(b) => unsafe { Output::new_unchecked(a / b) },
            Err(_) => {
                // Only non-zero case when |other| overflows Output::Raw:
                // signed MIN (-2^(W-1)) divided by unsigned +2^(W-1) == -1.
                if can_hit_min_neg1 && a == Output::Raw::MIN {
                    let one = Other::Raw::MAX >> (Other::Raw::BITS - 1);
                    if (other.raw() - one).try_into().is_ok() {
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
