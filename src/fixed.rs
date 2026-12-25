use crate::*;

// This file defines the core fixed-point types of the fp crate:
// I8, U8, I16, U16, I32, U32, I64, U64, I128, U128, Isize, Usize.
// It then implements the fp::Num trait for all of them.

// Because Rust does not provide suitable traits on the integers,
// we have to use per-type macros instead of writing a generic impl.

macro_rules! fp_impl_common {
    // This block is shared between the signed and unsigned impls
    // of a given size (e.g. I32 and U32).
    ($T:ty, $BITS:ident, $SHIFT:ident) => {
        type Raw = $T;
        const BITS: u32 = {
            assert!(
                $BITS <= <$T>::BITS,
                concat!("too many bits for ", stringify!($T))
            );
            $BITS
        };
        const SHIFT: i32 = $SHIFT;
        const ZERO: Self = {
            let _ = Self::BITS; // force the compile-time check that T is wide enough for BITS
            Self(0)
        };
        const MAX: Self = Self(if Self::BITS == 0 {
            0
        } else {
            // n.b. shifting by >= T::BITS is undefined for integer types!
            <$T>::MAX >> (<$T>::BITS - Self::BITS)
        });
        unsafe fn new_unchecked(raw: $T) -> Self {
            let _ = Self::BITS; // force the compile-time check that T is wide enough for BITS
            debug_assert!(raw >= Self::MIN.0 && raw <= Self::MAX.0);
            Self(raw)
        }
        fn raw(self) -> $T {
            let _ = Self::BITS; // force the compile-time check that T is wide enough for BITS
            unsafe {
                core::hint::assert_unchecked(self.0 >= Self::MIN.0);
                core::hint::assert_unchecked(self.0 <= Self::MAX.0);
            }
            self.0
        }
    };
}

macro_rules! fp_signed_unsigned_impl {
    ($I:ident($i:ty), $U:ident($u:ty)) => {
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
        /// [`#[repr(transparent)]`](https://doc.rust-lang.org/reference/type-layout.html#the-transparent-representation)
        /// struct containing
        #[doc = concat!("[`", stringify!($i), "`]")]
        /// interpreted as a signed fixed-point number.
        ///
        /// Implements the trait [`fp::Num`](Num) for fixed-point manipulation.
        pub struct $I<const BITS: u32, const SHIFT: i32, const FULL: bool = true>($i);

        unsafe impl<const BITS: u32, const SHIFT: i32, const FULL: bool> Num
            for $I<BITS, SHIFT, FULL>
        {
            fp_impl_common!($i, BITS, SHIFT);
            const FULL: bool = FULL;
            const SIGNED: bool = true;
            const MIN: Self = Self(if Self::BITS == 0 {
                0
            } else {
                // n.b. shifting by >= T::BITS is undefined for integer types!
                (<$i>::MIN >> (<$i>::BITS - Self::BITS)) + (!FULL as $i)
            });
        }

        impl<const BITS: u32, const SHIFT: i32, const FULL: bool> TryFrom<f32>
            for $I<BITS, SHIFT, FULL>
        {
            type Error = RangeError;
            fn try_from(val: f32) -> Result<Self, RangeError> {
                Self::from_f32(val)
            }
        }

        impl<const BITS: u32, const SHIFT: i32, const FULL: bool> TryFrom<f64>
            for $I<BITS, SHIFT, FULL>
        {
            type Error = RangeError;
            fn try_from(val: f64) -> Result<Self, RangeError> {
                Self::from_f64(val)
            }
        }

        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
        /// [`#[repr(transparent)]`](https://doc.rust-lang.org/reference/type-layout.html#the-transparent-representation)
        /// struct containing
        #[doc = concat!("[`", stringify!($u), "`]")]
        /// interpreted as an unsigned fixed-point number.
        ///
        /// Implements the trait [`fp::Num`](Num) for fixed-point manipulation.
        pub struct $U<const BITS: u32, const SHIFT: i32>($u);

        unsafe impl<const BITS: u32, const SHIFT: i32> Num for $U<BITS, SHIFT> {
            fp_impl_common!($u, BITS, SHIFT);
            const FULL: bool = true;
            const SIGNED: bool = false;
            const MIN: Self = Self::ZERO;
        }

        impl<const BITS: u32, const SHIFT: i32> TryFrom<f32> for $U<BITS, SHIFT> {
            type Error = RangeError;
            fn try_from(val: f32) -> Result<Self, RangeError> {
                Self::from_f32(val)
            }
        }

        impl<const BITS: u32, const SHIFT: i32> TryFrom<f64> for $U<BITS, SHIFT> {
            type Error = RangeError;
            fn try_from(val: f64) -> Result<Self, RangeError> {
                Self::from_f64(val)
            }
        }
    };
}

fp_signed_unsigned_impl!(I8(i8), U8(u8));
fp_signed_unsigned_impl!(I16(i16), U16(u16));
fp_signed_unsigned_impl!(I32(i32), U32(u32));
fp_signed_unsigned_impl!(I64(i64), U64(u64));
fp_signed_unsigned_impl!(I128(i128), U128(u128));
fp_signed_unsigned_impl!(Isize(isize), Usize(usize));
