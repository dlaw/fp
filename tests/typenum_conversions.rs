#![cfg(feature = "typenum")]

mod common;

use common::probe;
use fp::*;

#[test]
fn native_conversions() {
    // Lossless native integer -> fp From conversions (S >= 0)
    let u8_exact: U8<8, 0> = 255u8.into();
    assert_eq!(u8_exact.raw(), 255);
    let u8_to_u16_shl: U16<12, 4> = 255u8.into();
    assert_eq!(u8_to_u16_shl.raw(), 255 << 4);
    let u8_to_i16_native: I16<9, 0, false> = 255u8.into();
    assert_eq!(u8_to_i16_native.raw(), 255);
    let i8_exact: I8<8, 0, true> = (-128i8).into();
    assert_eq!(i8_exact.raw(), -128);
    let i8_to_i16_shl: I16<12, 4, true> = (-128i8).into();
    assert_eq!(i8_to_i16_shl.raw(), -128 << 4);
    let i8_to_i16_sym: I16<9, 0, false> = (-128i8).into();
    assert_eq!(i8_to_i16_sym.raw(), -128);
    let i16_to_i32_s1: I32<17, 1, true> = i16::MIN.into();
    assert_eq!(i16_to_i32_s1.raw(), (i16::MIN as i32) << 1);
    let u8_to_i16_s1: I16<10, 1, false> = 255u8.into();
    assert_eq!(u8_to_i16_s1.raw(), 510);
    let u8_to_usize_native: Usize<12, 4> = 255u8.into();
    assert_eq!(u8_to_usize_native.raw(), 255 << 4);
    let isize_exact: Isize<{ isize::BITS }, 0, true> = (-42isize).into();
    assert_eq!(isize_exact.raw(), -42);

    // Lossless fp -> native integer From conversions (S <= 0)
    let from_u8: u8 = U8::<8, 0>::MAX.into();
    assert_eq!(from_u8, 255);
    let from_u8_shl: u8 = U8::<4, -4>::MAX.into();
    assert_eq!(from_u8_shl, 240);
    let from_u8_to_i8: i8 = U8::<7, 0>::MAX.into();
    assert_eq!(from_u8_to_i8, 127);
    let from_u8_to_i8_shl: i8 = U8::<4, -3>::MAX.into();
    assert_eq!(from_u8_to_i8_shl, 120);
    let from_u8_to_i16: i16 = U8::<8, 0>::MAX.into();
    assert_eq!(from_u8_to_i16, 255);
    let from_i8: i8 = I8::<8, 0, false>::MIN.into();
    assert_eq!(from_i8, -127);
    let from_i8_shl: i8 = I8::<4, -4, true>::MIN.into();
    assert_eq!(from_i8_shl, -128);
    let from_i8_to_isize: isize = I8::<8, 0, true>::MIN.into();
    assert_eq!(from_i8_to_isize, -128);
    let from_u16_to_u8: u8 = U16::<8, 0>::MAX.into();
    assert_eq!(from_u16_to_u8, 255);
    let from_i16_to_i8: i8 = I16::<8, 0, true>::MIN.into();
    assert_eq!(from_i16_to_i8, -128);

    // Exact fp -> f32 / f64 From/Into conversions across full float shift extremes
    let f32_max: f32 = U32::<24, -104>::MAX.into();
    assert_eq!(f32_max, f32::MAX);
    assert_eq!(f32::from(I32::<25, 0, true>::MIN), -16_777_216.0);
    assert_eq!(f32::from(I32::<25, -103, true>::MIN), -2_f32.powi(127));
    assert_eq!(f32::from(I64::<25, -104, false>::MIN), f32::MIN);
    assert_eq!(f32::from(I64::<25, -104, false>::MAX), f32::MAX);
    assert_eq!(f32::from(I32::<25, 149>::new(1).unwrap()), f32::from_bits(1));
    assert_eq!(f32::from(I16::<0, -127>::ZERO), 0.0);
    let f64_max: f64 = U64::<53, -971>::MAX.into();
    assert_eq!(f64_max, f64::MAX);
    assert_eq!(f64::from(I64::<54, 0, true>::MIN), -9_007_199_254_740_992.0);
    assert_eq!(f64::from(I64::<54, -970, true>::MIN), -2_f64.powi(1023));
    assert_eq!(f64::from(I64::<54, -971, false>::MIN), f64::MIN);
    assert_eq!(f64::from(I64::<54, -971, false>::MAX), f64::MAX);
    assert_eq!(f64::from(U64::<53, 1074>::new(1).unwrap()), f64::from_bits(1));
    assert_eq!(f64::from(I16::<0, -1023>::ZERO), 0.0);
}

#[test]
fn conversion_bounds() {
    // No fp <-> fp From or TryFrom impls (other than core's reflexive From<T> for T)
    assert!(!probe!(U8<4, 0>, U8<8, 0>, B: From<A>));
    assert!(!probe!(U8<4, 0>, U8<8, 0>, B: TryFrom<A>));
    assert!(!probe!(I8<4, 0, false>, I8<4, 0, true>, B: From<A>));
    assert!(!probe!(U8<8, 0>, I16<9, 0>, B: From<A>));
    assert!(!probe!(U8<8, 0>, I16<9, 0>, B: TryFrom<A>));
    assert!(!probe!(I8<8, 0>, U8<8, 0>, B: TryFrom<A>));
    assert!(!probe!(I8<8, 0>, I16<16, 0>, B: TryFrom<A>));

    // float -> fp has TryFrom impls, but no From impls
    assert!(!probe!(f32, U8<8, 0>, B: From<A>));
    assert!(probe!(f32, U8<8, 0>, B: TryFrom<A>));
    assert!(probe!(f32, I8<8, 0, true>, B: TryFrom<A>));
    assert!(!probe!(f64, U64<53, 0>, B: From<A>));
    assert!(probe!(f64, U64<53, 0>, B: TryFrom<A>));
    assert!(probe!(f64, I64<54, 0, true>, B: TryFrom<A>));

    // Shift-, bit-, and FULL-aware integer <-> fp From bounds (no custom TryFrom impls)
    assert!(probe!(u8, U8<8, 0>, B: From<A>));
    assert!(!probe!(u8, U8<7, 0>, B: From<A>));
    assert!(!probe!(u8, U8<7, 0>, B: TryFrom<A>));
    assert!(!probe!(u8, U8<8, 1>, B: From<A>));
    assert!(!probe!(u8, U8<8, { -1 }>, B: From<A>));
    assert!(!probe!(u16, U8<8, 0>, B: From<A>));
    assert!(!probe!(u16, U8<8, 0>, B: TryFrom<A>));
    assert!(probe!(u8, U16<12, 4>, B: From<A>));
    assert!(!probe!(u8, U16<12, 5>, B: From<A>));
    assert!(!probe!(u8, U16<12, { -1 }>, B: From<A>));
    assert!(!probe!(u8, U16<17, 0>, B: From<A>));
    assert!(!probe!(u8, I8<8, 0, true>, B: From<A>));
    assert!(!probe!(u8, I8<8, 0, true>, B: TryFrom<A>));
    assert!(probe!(u8, I16<9, 0, false>, B: From<A>));
    assert!(probe!(u8, I16<10, 1, false>, B: From<A>));
    assert!(!probe!(u8, I16<10, 2, false>, B: From<A>));
    assert!(!probe!(u8, I16<10, { -1 }, false>, B: From<A>));
    assert!(!probe!(u8, I16<8, 0, true>, B: From<A>));
    assert!(probe!(i8, I8<8, 0, true>, B: From<A>));
    assert!(!probe!(i8, I8<8, 0, false>, B: From<A>));
    assert!(!probe!(i8, I8<8, 0, false>, B: TryFrom<A>));
    assert!(!probe!(i8, I8<7, 0, true>, B: From<A>));
    assert!(!probe!(i16, I8<8, 0, true>, B: TryFrom<A>));
    assert!(probe!(i16, I32<17, 0, true>, B: From<A>));
    assert!(probe!(i16, I32<17, 1, true>, B: From<A>));
    assert!(!probe!(i16, I32<17, 2, true>, B: From<A>));
    assert!(!probe!(i16, I32<17, { -1 }, true>, B: From<A>));
    assert!(probe!(i16, I32<17, 0, false>, B: From<A>));
    assert!(!probe!(i16, I32<17, 1, false>, B: From<A>));
    assert!(!probe!(i16, I32<17, { -1 }, false>, B: From<A>));
    assert!(!probe!(i8, U8<8, 0>, B: From<A>));
    assert!(!probe!(i8, U8<8, 0>, B: TryFrom<A>));
    assert!(!probe!(i8, U16<16, 0>, B: From<A>));

    assert!(probe!(U8<8, 0>, u8, B: From<A>));
    assert!(probe!(U8<4, { -4 }>, u8, B: From<A>));
    assert!(!probe!(U8<5, { -4 }>, u8, B: From<A>));
    assert!(!probe!(U8<4, { -5 }>, u8, B: From<A>));
    assert!(!probe!(U8<4, 1>, u8, B: From<A>));
    assert!(!probe!(U8<9, 0>, u16, B: From<A>));
    assert!(probe!(U16<8, 0>, u8, B: From<A>));
    assert!(probe!(U16<7, { -1 }>, u8, B: From<A>));
    assert!(!probe!(U16<8, { -1 }>, u8, B: From<A>));
    assert!(!probe!(U16<16, 0>, u8, B: From<A>));
    assert!(!probe!(U16<16, 0>, u8, B: TryFrom<A>));
    assert!(probe!(U8<7, 0>, i8, B: From<A>));
    assert!(probe!(U8<4, { -3 }>, i8, B: From<A>));
    assert!(!probe!(U8<4, { -4 }>, i8, B: From<A>));
    assert!(!probe!(U8<8, 0>, i8, B: From<A>));
    assert!(!probe!(U8<8, 0>, i8, B: TryFrom<A>));
    assert!(probe!(U8<8, 0>, i16, B: From<A>));
    assert!(probe!(I8<8, 0, true>, i8, B: From<A>));
    assert!(probe!(I8<8, 0, false>, i8, B: From<A>));
    assert!(probe!(I8<4, { -4 }, true>, i8, B: From<A>));
    assert!(!probe!(I8<5, { -4 }, false>, i8, B: From<A>));
    assert!(!probe!(I8<4, 1, true>, i8, B: From<A>));
    assert!(probe!(I16<8, 0, true>, i8, B: From<A>));
    assert!(!probe!(I16<9, 0, false>, i8, B: From<A>));
    assert!(!probe!(I16<16, 0, true>, i8, B: TryFrom<A>));
    assert!(!probe!(I8<0, 0, true>, u8, B: From<A>));
    assert!(!probe!(I8<0, 0, true>, u8, B: TryFrom<A>));

    // Exact typenum fp -> f32 / f64 From/Into boundary checks
    assert!(probe!(U32<24, 0>, f32, A: Into<B>));
    assert!(!probe!(U32<25, 0>, f32, A: Into<B>));
    assert!(!probe!(U8<9, 0>, f32, A: Into<B>));
    assert!(probe!(I32<25, 0, true>, f32, A: Into<B>));
    assert!(!probe!(I32<26, 0, true>, f32, A: Into<B>));
    assert!(probe!(U32<24, { -104 }>, f32, A: Into<B>));
    assert!(!probe!(U32<24, { -105 }>, f32, A: Into<B>));
    assert!(probe!(I32<25, { -103 }, true>, f32, A: Into<B>));
    assert!(!probe!(I32<25, { -104 }, true>, f32, A: Into<B>));
    assert!(probe!(I64<25, { -104 }, false>, f32, A: Into<B>));
    assert!(!probe!(I64<25, { -105 }, false>, f32, A: Into<B>));
    assert!(probe!(I32<25, 149>, f32, A: Into<B>));
    assert!(!probe!(I32<25, 150>, f32, A: Into<B>));
    assert!(probe!(I16<0, { -127 }>, f32, A: Into<B>));
    assert!(!probe!(I16<0, { -128 }>, f32, A: Into<B>));

    assert!(probe!(U64<53, 0>, f64, A: Into<B>));
    assert!(!probe!(U64<54, 0>, f64, A: Into<B>));
    assert!(!probe!(U8<9, 0>, f64, A: Into<B>));
    assert!(probe!(I64<54, 0, true>, f64, A: Into<B>));
    assert!(!probe!(I64<55, 0, true>, f64, A: Into<B>));
    assert!(probe!(U64<53, { -971 }>, f64, A: Into<B>));
    assert!(!probe!(U64<53, { -972 }>, f64, A: Into<B>));
    assert!(probe!(I64<54, { -970 }, true>, f64, A: Into<B>));
    assert!(!probe!(I64<54, { -971 }, true>, f64, A: Into<B>));
    assert!(probe!(I64<54, { -971 }, false>, f64, A: Into<B>));
    assert!(!probe!(I64<54, { -972 }, false>, f64, A: Into<B>));
    assert!(probe!(U64<53, 1074>, f64, A: Into<B>));
    assert!(!probe!(U64<53, 1075>, f64, A: Into<B>));
    assert!(probe!(I16<0, { -1023 }>, f64, A: Into<B>));
    assert!(!probe!(I16<0, { -1024 }>, f64, A: Into<B>));
}
