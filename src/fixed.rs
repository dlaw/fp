use crate::*;

// This file defines the core fixed-point types of the fp crate:
// I8, U8, I16, U16, I32, U32, I64, U64, I128, U128, Isize, Usize.
// It then implements the fp::Num trait for all of them.

// Because Rust does not provide suitable traits on the integers,
// we have to use per-type macros instead of writing a generic impl.

macro_rules! fp_impl {
    (signed $Name:ident($raw:ty)) => {
        fp_impl!(@define
            $Name($raw),
            "a signed",
            [const FULL: bool = false],
            [const FULL: bool],
            [FULL],
            const FULL: bool = FULL;
            const SIGNED: bool = true;
            const MIN: Self = Self(if Self::BITS == 0 {
                0
            } else {
                // n.b. shifting by >= T::BITS is undefined for integer types!
                (<$raw>::MIN >> (<$raw>::BITS - Self::BITS)) + (!FULL as $raw)
            });
        );
    };
    (unsigned $Name:ident($raw:ty)) => {
        fp_impl!(@define
            $Name($raw),
            "an unsigned",
            [],
            [],
            [],
            const FULL: bool = true;
            const SIGNED: bool = false;
            const MIN: Self = Self::ZERO;
        );
    };
    (@define
        $Name:ident($raw:ty),
        $kind:literal,
        [$(const $sp:ident: $st:ty = $sd:expr)?],
        [$(const $ip:ident: $it:ty)?],
        [$($arg:ident)?],
        $($num_extra:item)*
    ) => {
        #[repr(transparent)]
        #[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
        /// [`#[repr(transparent)]`](https://doc.rust-lang.org/reference/type-layout.html#the-transparent-representation)
        /// struct containing
        #[doc = concat!("[`", stringify!($raw), "`] interpreted as ", $kind, " fixed-point number.")]
        ///
        /// Implements the trait [`fp::Num`](Num) for fixed-point manipulation.
        pub struct $Name<const BITS: u32, const SHIFT: i32 $(, const $sp: $st = $sd)?>($raw);

        unsafe impl<const BITS: u32, const SHIFT: i32 $(, const $ip: $it)?> Num
            for $Name<BITS, SHIFT $(, $arg)?>
        {
            type Raw = $raw;
            const BITS: u32 = {
                assert!(
                    BITS <= <$raw>::BITS,
                    concat!("too many bits for ", stringify!($raw))
                );
                BITS
            };
            const SHIFT: i32 = SHIFT;
            const ZERO: Self = {
                let _ = Self::BITS; // force the compile-time check that T is wide enough for BITS
                Self(0)
            };
            const MAX: Self = Self(if Self::BITS == 0 {
                0
            } else {
                // n.b. shifting by >= T::BITS is undefined for integer types!
                <$raw>::MAX >> (<$raw>::BITS - Self::BITS)
            });
            $($num_extra)*
            unsafe fn new_unchecked(raw: $raw) -> Self {
                let _ = Self::BITS; // force the compile-time check that T is wide enough for BITS
                debug_assert!(raw >= Self::MIN.0 && raw <= Self::MAX.0);
                Self(raw)
            }
            fn raw(self) -> $raw {
                let _ = Self::BITS; // force the compile-time check that T is wide enough for BITS
                unsafe {
                    core::hint::assert_unchecked(self.0 >= Self::MIN.0);
                    core::hint::assert_unchecked(self.0 <= Self::MAX.0);
                }
                self.0
            }
        }

        // Standalone const impl of `Num::try_from_f64`; can be deleted once `const` trait methods are stabilized.
        impl<const BITS: u32, const SHIFT: i32 $(, const $ip: $it)?>
            $Name<BITS, SHIFT $(, $arg)?>
        {
            /// Returns the fixed-point number of type `Self` which has a logical value
            /// of `val`, or returns a [`RangeError`] if `val` is out of range or `NaN`.
            /// Requires `-1023 <= SHIFT <= 1074`.
            pub const fn try_from_f64(val: f64) -> Result<Self, RangeError> {
                const MIN_SHIFT: i32 = 1 - f64::MAX_EXP;
                const MAX_SHIFT: i32 = f64::MANTISSA_DIGITS as i32 - f64::MIN_EXP;
                const {
                    assert!(
                        SHIFT >= MIN_SHIFT && SHIFT <= MAX_SHIFT,
                        "shift out of float range"
                    );
                }
                let lsb = if SHIFT < -f64::MIN_EXP {
                    let exp = (2 - f64::MIN_EXP - SHIFT) as u64;
                    f64::from_bits(exp << (f64::MANTISSA_DIGITS - 1))
                } else {
                    f64::from_bits(1u64 << (MAX_SHIFT - SHIFT) as u32)
                };
                let exact_bounds = Self::BITS <= f64::MANTISSA_DIGITS + Self::SIGNED as u32;

                let min = (Self::MIN.0 as f64) * lsb;
                let min_ok = val > min
                    || (val == min && (Self::FULL || exact_bounds) && min.is_finite());

                let max = (Self::MAX.0 as f64) * lsb;
                let max_ok = val < max || (val == max && exact_bounds && max.is_finite());

                match (min_ok, max_ok) {
                    (true, true) => Ok(Self((val / lsb) as $raw)),
                    (false, true) => Err(RangeError::TooSmall),
                    (true, false) => Err(RangeError::TooLarge),
                    (false, false) => Err(RangeError::NotANumber),
                }
            }
        }

        impl<const BITS: u32, const SHIFT: i32 $(, const $ip: $it)?> TryFrom<f32>
            for $Name<BITS, SHIFT $(, $arg)?>
        {
            type Error = RangeError;
            fn try_from(val: f32) -> Result<Self, RangeError> {
                Self::try_from_f32(val)
            }
        }

        impl<const BITS: u32, const SHIFT: i32 $(, const $ip: $it)?> TryFrom<f64>
            for $Name<BITS, SHIFT $(, $arg)?>
        {
            type Error = RangeError;
            fn try_from(val: f64) -> Result<Self, RangeError> {
                <Self as Num>::try_from_f64(val)
            }
        }

        impl<const BITS: u32, const SHIFT: i32 $(, const $ip: $it)?> core::fmt::Debug
            for $Name<BITS, SHIFT $(, $arg)?>
        {
            #[doc = concat!(
                "Formats as `",
                stringify!($Name),
                "<BITS, SHIFT",
                $(", ", stringify!($arg),)?
                ">(raw)`."
            )]
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(f, "{}<{}, {}", stringify!($Name), BITS, SHIFT)?;
                $(write!(f, ", {}", $arg)?;)?
                f.write_str(">(")?;
                core::fmt::Debug::fmt(&self.0, f)?;
                f.write_str(")")
            }
        }

        impl<const BITS: u32, const SHIFT: i32 $(, const $ip: $it)?> core::fmt::Display
            for $Name<BITS, SHIFT $(, $arg)?>
        {
            /// Formats [`self.as_f64()`](Num::as_f64) using `f64`'s [`Display`](core::fmt::Display) implementation.
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::Display::fmt(&self.as_f64(), f)
            }
        }
    };
}

fp_impl!(signed I8(i8));
fp_impl!(unsigned U8(u8));
fp_impl!(signed I16(i16));
fp_impl!(unsigned U16(u16));
fp_impl!(signed I32(i32));
fp_impl!(unsigned U32(u32));
fp_impl!(signed I64(i64));
fp_impl!(unsigned U64(u64));
fp_impl!(signed I128(i128));
fp_impl!(unsigned U128(u128));
fp_impl!(signed Isize(isize));
fp_impl!(unsigned Usize(usize));
