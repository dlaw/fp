// This file implements the fp::Num trait for all of the standard integer types.
// Rust doesn't provide traits for these attributes, so we must use a macro.

macro_rules! int_impl {
    ($T:ty, $signed:expr) => {
        #[doc = concat!(
            "Every [`", stringify!($T), "`] is a fixed-point number ",
            "with [`", stringify!($T), "::BITS`] bits and zero shift.",
        )]
        unsafe impl crate::Num for $T {
            type Raw = $T;
            const BITS: u32 = <$T>::BITS;
            const SHIFT: i32 = 0;
            const FULL: bool = true;
            const ZERO: Self = 0;
            const MIN: Self = <$T>::MIN;
            const MAX: Self = <$T>::MAX;
            const SIGNED: bool = $signed;
            #[inline]
            #[doc = concat!("Returns `raw`. Not actually unsafe when `Self` is [`", stringify!($T), "`].")]
            unsafe fn new_unchecked(raw: Self) -> Self {
                raw
            }
            #[inline]
            /// Returns `self`.
            fn raw(self) -> Self {
                self
            }
            #[inline]
            #[doc = concat!("Returns `val.to_int_unchecked::<", stringify!($T), ">()`.")]
            unsafe fn from_f32_unchecked(val: f32) -> Self {
                unsafe { val.to_int_unchecked() }
            }
            #[inline]
            #[doc = concat!("Returns `val.to_int_unchecked::<", stringify!($T), ">()`.")]
            unsafe fn from_f64_unchecked(val: f64) -> Self {
                unsafe { val.to_int_unchecked() }
            }
            #[inline]
            /// Returns `self as f32`.
            fn as_f32(self) -> f32 {
                self as f32
            }
            #[inline]
            /// Returns `self as f64`.
            fn as_f64(self) -> f64 {
                self as f64
            }
        }
    };
}

int_impl!(u8, false);
int_impl!(i8, true);
int_impl!(u16, false);
int_impl!(i16, true);
int_impl!(u32, false);
int_impl!(i32, true);
int_impl!(u64, false);
int_impl!(i64, true);
int_impl!(u128, false);
int_impl!(i128, true);
int_impl!(usize, false);
int_impl!(isize, true);
