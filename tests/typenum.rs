#![cfg(feature = "typenum")]

use core::marker::PhantomData;
use core::ops::{Add, Div, Mul, Neg, Sub};
use fp::*;

fn check_add<A: Num + Add<B, Output = O>, B: Num, O: Num>(a: A, b: B)
where
    O::Raw: TryFrom<A::Raw> + TryFrom<B::Raw>,
{
    let x = a + b;
    let y: O = Num::add(a, b);
    assert_eq!(x, y);
    assert_eq!(O::BITS, A::BITS.max(B::BITS) + 1);
    assert_eq!(O::SHIFT, A::SHIFT);
    assert_eq!(O::FULL, !O::SIGNED || (A::BITS == B::BITS && A::FULL && B::FULL));
}

fn check_sub<A: Num + Sub<B, Output = O>, B: Num, O: Num>(a: A, b: B)
where
    O::Raw: TryFrom<A::Raw> + TryFrom<B::Raw>,
{
    let x = a - b;
    let y: O = Num::sub(a, b);
    assert_eq!(x, y);
    assert_eq!(O::BITS, A::BITS.max(B::BITS) + 1);
    assert_eq!(O::SHIFT, A::SHIFT);
    assert!(!O::FULL);
}

fn check_neg<A: Num + Neg<Output = O>, O: Num>(a: A)
where
    O::Raw: TryFrom<A::Raw>,
{
    let x = -a;
    let y: O = Num::neg(a);
    assert_eq!(x, y);
    assert_eq!(O::BITS, A::BITS + A::FULL as u32);
    assert_eq!(O::SHIFT, A::SHIFT);
    assert!(!O::FULL);
}

fn check_mul<A: Num + Mul<B, Output = O>, B: Num, O: Num>(a: A, b: B)
where
    O::Raw: TryFrom<A::Raw> + TryFrom<B::Raw>,
{
    let x = a * b;
    let y: O = Num::mul(a, b);
    assert_eq!(x, y);
    let expected_bits = if A::SIGNED && B::SIGNED && !(A::FULL && B::FULL) {
        (A::BITS + B::BITS).saturating_sub(1)
    } else {
        A::BITS + B::BITS
    };
    assert_eq!(O::BITS, expected_bits);
    assert_eq!(O::SHIFT, A::SHIFT + B::SHIFT);
    assert_eq!(O::FULL, !O::SIGNED);
}

fn check_div<A: Num + Div<B, Output = O>, B: Num, O: Num>(a: A, b: B)
where
    O::Raw: TryFrom<A::Raw> + TryFrom<B::Raw>,
{
    let x = a / b;
    let y: O = Num::div(a, b);
    assert_eq!(x, y);
    assert_eq!(O::BITS, A::BITS + (B::SIGNED && A::FULL) as u32);
    assert_eq!(O::SHIFT, A::SHIFT - B::SHIFT);
    assert_eq!(O::FULL, !B::SIGNED && A::FULL);
}

#[test]
fn consistency_with_num_ops() {
    // BITS = 0, asymmetric widths, max-bit boundaries, signed/unsigned, FULL, and arbitrary S
    check_add(I8::<0, 1000>::ZERO, I8::<0, 1000>::ZERO);
    check_add(I8::<7, { -1000 }>::MIN, I8::<3, { -1000 }>::MAX);
    check_add(I8::<7, 0, true>::MIN, I8::<7, 0, true>::MIN);
    check_add(I8::<7, 0, true>::MIN, I8::<7, 0, false>::MIN);
    check_add(U8::<7, 0>::MAX, U8::<7, 0>::MAX);
    check_add(U128::<3, 41>::MAX, U128::<127, 41>::MAX);
    check_sub(U8::<7, 5>::ZERO, U8::<7, 5>::MAX);
    check_sub(I16::<0, { -3 }>::ZERO, I16::<15, { -3 }>::MIN);
    check_neg(I8::<7, { -128 }>::MIN);
    check_neg(I8::<8, { -128 }, false>::MIN);
    check_neg(U32::<0, 149>::ZERO);
    check_neg(Usize::<12, 0>::MAX);

    // All 4 signedness combinations + FULL = false bounds for Mul & Div + f32 shift range
    check_mul(I8::<0, { -128 }>::ZERO, I8::<0, 149>::ZERO);
    check_mul(I8::<0, 0, false>::ZERO, I8::<0, 0, false>::ZERO);
    check_mul(I8::<4, 0, false>::MIN, I8::<5, 0, true>::MIN);
    check_mul(I8::<4, 0, true>::MIN, I8::<5, 0, false>::MIN);
    check_mul(I8::<4, 0, false>::MIN, I8::<5, 0, false>::MIN);
    check_mul(I128::<65, 0, false>::MIN, I128::<64, 0, true>::MIN);
    check_mul(I32::<16, 149>::MIN, U32::<16, { -128 }>::MAX);
    check_mul(U32::<4, 128>::MAX, I32::<5, 127>::MIN);
    check_mul(U64::<32, { -128 }>::MAX, U64::<32, { -127 }>::MAX);

    check_div(I32::<0, 149>::ZERO, I32::<4, { -106 }>::MAX);
    check_div(I8::<7, { -128 }>::MIN, I8::<4, 127>::new(-1).unwrap());
    check_div(I8::<8, 0, false>::MIN, I8::<8, 0, true>::new(-1).unwrap());
    check_div(U16::<16, 10>::MAX, U16::<16, { -5 }>::new(3).unwrap());
    check_div(U128::<128, 0>::MAX, U128::<128, 0>::new(3).unwrap());
    check_div(U32::<31, 0>::MAX, I32::<4, 0>::new(-1).unwrap());
    check_div(I32::<32, 0>::MIN, U32::<16, 0>::new(2).unwrap());
    check_div(I32::<32, 0, false>::MIN, U32::<16, 0>::new(2).unwrap());

    // Type inference without output annotations
    let inferred = I32::<3, 2>::new(3).unwrap() + I32::<5, 2>::new(2).unwrap();
    let _: I32<6, 2, false> = inferred;
    assert_eq!(inferred.raw(), 5);
    let u_sum = U8::<7, 0>::MAX + U8::<7, 0>::MAX;
    let _: U8<8, 0> = u_sum;
    assert_eq!(u_sum.raw(), 254);
}

#[test]
fn cross_width_promotion() {
    // Add (both directions, signed/unsigned, FULL preservation)
    let a: U16<16, 0> = U8::<8, 0>::MAX + U16::<15, 0>::MAX;
    assert_eq!(a.raw(), 255 + 32767);
    let a_rev: U16<16, 0> = U16::<15, 0>::MAX + U8::<8, 0>::MAX;
    assert_eq!(a_rev, a);
    let i_full: I16<9, 2, true> = I8::<8, 2, true>::MIN + I16::<8, 2, true>::MIN;
    assert_eq!(i_full.raw(), -256);
    let i_asym: I32<17, -3, false> = I32::<16, -3, true>::MIN + I8::<8, -3, true>::MIN;
    assert_eq!(i_asym.raw(), -32768 - 128);
    let u_wide: U128<128, 0> = U8::<8, 0>::MAX + U128::<127, 0>::MAX;
    assert_eq!(u_wide.raw(), 255 + (u128::MAX >> 1));

    // Sub (both directions, signed/unsigned)
    let su: I16<9, 0, false> = U8::<8, 0>::ZERO - U16::<8, 0>::MAX;
    assert_eq!(su.raw(), -255);
    let su_rev: I16<9, 0, false> = U16::<8, 0>::ZERO - U8::<8, 0>::MAX;
    assert_eq!(su_rev.raw(), -255);
    let si: I16<16, 1, false> = I8::<8, 1, true>::MIN - I16::<15, 1, true>::MAX;
    assert_eq!(si.raw(), -128 - 16383);

    // Mul (all 4 signedness combinations, both width orders, FULL = false saving a bit)
    let mu: U16<16, 3> = U8::<8, 1>::MAX * U16::<8, 2>::MAX;
    assert_eq!(mu.raw(), 255 * 255);
    let mu_rev: U16<16, 3> = U16::<8, 2>::MAX * U8::<8, 1>::MAX;
    assert_eq!(mu_rev, mu);
    let miu: I16<16, 0, false> = I8::<8, 0, true>::MIN * U16::<8, 0>::MAX;
    assert_eq!(miu.raw(), -128 * 255);
    let mui: I16<16, 0, false> = U8::<8, 0>::MAX * I16::<8, 0, true>::MIN;
    assert_eq!(mui.raw(), 255 * -128);
    let mui_rev: I16<16, 0, false> = U16::<8, 0>::MAX * I8::<8, 0, true>::MIN;
    assert_eq!(mui_rev.raw(), 255 * -128);
    let mii_full: I16<16, 0, false> = I8::<8, 0, true>::MIN * I16::<8, 0, true>::MIN;
    assert_eq!(mii_full.raw(), -128 * -128);
    let mii_sym: I16<16, 0, false> = I8::<8, 0, false>::MIN * I16::<9, 0, true>::MIN;
    assert_eq!(mii_sym.raw(), -127 * -256);

    // Div (all 4 signedness combinations, both width orders)
    let du: U16<8, 2> = U8::<8, 5>::MAX / U16::<16, 3>::new(5).unwrap();
    assert_eq!(du.raw(), 51);
    let du_rev: U16<16, -2> = U16::<16, 3>::MAX / U8::<8, 5>::new(255).unwrap();
    assert_eq!(du_rev.raw(), 257);
    let diu: I16<8, 0, true> = I8::<8, 0, true>::MIN / U16::<16, 0>::new(2).unwrap();
    assert_eq!(diu.raw(), -64);
    let dui: I16<9, 0, false> = U8::<8, 0>::MAX / I16::<16, 0, true>::new(-1).unwrap();
    assert_eq!(dui.raw(), -255);
    let dii: I16<9, 0, false> = I8::<8, 0, true>::MIN / I16::<8, 0, true>::new(-1).unwrap();
    assert_eq!(dii.raw(), 128);
    let dii_rev: I16<16, 0, false> = I16::<16, 0, false>::MIN / I8::<8, 0, true>::new(-1).unwrap();
    assert_eq!(dii_rev.raw(), 32767);
}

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
    assert_eq!(f32::from(I32::<25, 0>::MIN), -16_777_216.0);
    assert_eq!(f32::from(I32::<25, -103>::MIN), -2_f32.powi(127));
    assert_eq!(f32::from(I64::<25, -104, false>::MIN), f32::MIN);
    assert_eq!(f32::from(I64::<25, -104, false>::MAX), f32::MAX);
    assert_eq!(f32::from(I32::<25, 149>::new(1).unwrap()), f32::from_bits(1));
    assert_eq!(f32::from(I16::<0, -127>::ZERO), 0.0);
    let f64_max: f64 = U64::<53, -971>::MAX.into();
    assert_eq!(f64_max, f64::MAX);
    assert_eq!(f64::from(I64::<54, 0>::MIN), -9_007_199_254_740_992.0);
    assert_eq!(f64::from(I64::<54, -970>::MIN), -2_f64.powi(1023));
    assert_eq!(f64::from(I64::<54, -971, false>::MIN), f64::MIN);
    assert_eq!(f64::from(I64::<54, -971, false>::MAX), f64::MAX);
    assert_eq!(f64::from(U64::<53, 1074>::new(1).unwrap()), f64::from_bits(1));
    assert_eq!(f64::from(I16::<0, -1023>::ZERO), 0.0);
}

// Autoref-based compile-time trait probes for exact boundary acceptance & rejection.
macro_rules! probe {
    ($A:ty, $B:ty, $($bound:tt)+) => {{
        #[allow(dead_code)]
        trait Yes { fn ok(&self) -> bool { true } }
        #[allow(dead_code)]
        trait No { fn ok(&self) -> bool { false } }
        struct P<A, B>(PhantomData<(A, B)>);
        impl<A, B> Yes for &P<A, B> where $($bound)+ {}
        impl<A, B> No for P<A, B> {}
        (&&P::<$A, $B>(PhantomData)).ok()
    }};
}

macro_rules! check_i8_pair {
    ($b0:literal, $b1:literal) => {
        let (b0, b1): (u32, u32) = ($b0, $b1);
        assert_eq!(probe!(I8<$b0, 0>, I8<$b1, 0>, A: Add<B>), b0.max(b1) < 8);
        assert_eq!(probe!(U8<$b0, 0>, U8<$b1, 0>, A: Add<B>), b0.max(b1) < 8);
        assert_eq!(probe!(U8<$b0, 0>, U8<$b1, 0>, A: Sub<B>), b0.max(b1) < 8);
        assert_eq!(probe!(I8<$b0, 0>, U8<$b1, 0>, A: Mul<B>), b0 + b1 <= 8);
        assert_eq!(probe!(U8<$b0, 0>, U8<$b1, 0>, A: Mul<B>), b0 + b1 <= 8);
        assert_eq!(probe!(I8<$b0, 0, true>, I8<$b1, 0, true>, A: Mul<B>), b0 + b1 <= 8);
        assert_eq!(probe!(I8<$b0, 0, false>, I8<$b1, 0, true>, A: Mul<B>), (b0 + b1).saturating_sub(1) <= 8);
        assert_eq!(probe!(I8<$b0, 0, true>, I8<$b1, 0, false>, A: Mul<B>), (b0 + b1).saturating_sub(1) <= 8);
        assert_eq!(probe!(I8<$b0, 0, false>, I8<$b1, 0, false>, A: Mul<B>), (b0 + b1).saturating_sub(1) <= 8);
        assert_eq!(probe!(I8<$b0, 0, true>, I8<$b1, 0, true>, A: Div<B>), b0 < 8);
        assert_eq!(probe!(I8<$b0, 0, false>, I8<$b1, 0, true>, A: Div<B>), b0 <= 8);
        assert_eq!(probe!(U8<$b0, 0>, I8<$b1, 0>, A: Div<B>), b0 < 8);
        assert_eq!(probe!(I8<$b0, 0>, U8<$b1, 0>, A: Div<B>), b0 <= 8);
        assert_eq!(probe!(U8<$b0, 0>, U8<$b1, 0>, A: Div<B>), b0 <= 8);
    };
}

macro_rules! check_i8_row {
    ($b0:literal; $($b1:literal),+) => {
        let b0: u32 = $b0;
        assert_eq!(probe!(I8<$b0, 0, true>, (), A: Neg), b0 < 8);
        assert_eq!(probe!(I8<$b0, 0, false>, (), A: Neg), b0 <= 8);
        assert_eq!(probe!(U8<$b0, 0>, (), A: Neg), b0 < 8);
        $(check_i8_pair!($b0, $b1);)+
    };
}

macro_rules! check_i8_matrix {
    ($($b:literal),+) => { $(check_i8_row!($b; 0, 1, 2, 3, 4, 5, 6, 7, 8);)+ };
}

#[test]
fn boundary_bounds() {
    // Exhaustive 0..=8 x 0..=8 consistency check against Num's const bit-width bounds
    check_i8_matrix!(0, 1, 2, 3, 4, 5, 6, 7, 8);

    // Out-of-range bits, shift mismatch, and shift-table boundaries (-256..=255)
    assert!(!probe!(I8<4, 0>, I8<4, 1>, A: Add<B>));
    assert!(!probe!(I8<4, 0>, I8<9, 0>, A: Div<B>));
    assert!(!probe!(I8<9, 0>, U8<4, 0>, A: Div<B>));
    assert!(!probe!(I8<9, 0, false>, (), A: Neg));
    assert!(!probe!(I8<9, 0, false>, I8<0, 0, false>, A: Mul<B>));
    assert!(!probe!(I8<0, 0, false>, I8<9, 0, false>, A: Mul<B>));
    assert!(probe!(I8<0, 128>, I8<8, 127>, A: Mul<B>));           // shift 255
    assert!(!probe!(I8<0, 128>, I8<8, 128>, A: Mul<B>));          // shift 256
    assert!(probe!(I8<4, { -128 }>, I8<4, 128>, A: Div<B>));      // shift -256
    assert!(!probe!(I8<4, { -128 }>, I8<4, 129>, A: Div<B>));     // shift -257

    // Cross-width bounds (narrow operand width enforced; no cross-width isize/usize)
    assert!(probe!(U8<8, 0>, U16<15, 0>, A: Add<B>));
    assert!(!probe!(U8<8, 0>, U16<16, 0>, A: Add<B>));
    assert!(!probe!(U8<9, 0>, U16<4, 0>, A: Add<B>));
    assert!(!probe!(U16<4, 0>, U8<9, 0>, A: Add<B>));
    assert!(probe!(U8<8, 0>, U16<8, 0>, A: Mul<B>));
    assert!(!probe!(U8<8, 0>, U16<9, 0>, A: Mul<B>));
    assert!(!probe!(U8<9, 0>, U16<0, 0>, A: Mul<B>));
    assert!(probe!(U8<8, 0>, I16<8, 0>, A: Div<B>));
    assert!(!probe!(U16<16, 0>, I8<8, 0>, A: Div<B>));
    assert!(!probe!(Usize<4, 0>, U8<4, 0>, A: Add<B>));
    assert!(!probe!(Isize<4, 0>, I16<4, 0>, A: Mul<B>));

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

    // Shl / Shr with Shift<N> boundary checks
    assert!(probe!(U8<8, 0>, Shift<256>, A: core::ops::Shl<B>));
    assert!(!probe!(U8<8, 0>, Shift<257>, A: core::ops::Shl<B>));
    assert!(probe!(U8<8, 0>, Shift<255>, A: core::ops::Shr<B>));
    assert!(!probe!(U8<8, 0>, Shift<256>, A: core::ops::Shr<B>));
    assert!(!probe!(U8<9, 0>, Shift<1>, A: core::ops::Shl<B>));
    assert!(!probe!(I8<9, 0, true>, Shift<1>, A: core::ops::Shr<B>));
    assert!(probe!(I8<8, 1000, false>, Shift<745>, A: core::ops::Shl<B>));
    assert!(!probe!(I8<8, 1000, false>, Shift<744>, A: core::ops::Shl<B>));
    assert!(probe!(I8<8, { -1000 }, true>, Shift<744>, A: core::ops::Shr<B>));
    assert!(!probe!(I8<8, { -1000 }, true>, Shift<743>, A: core::ops::Shr<B>));
}

#[test]
fn shift_ops() {
    let u = U8::<5, 2>::new(19).unwrap();
    let u_shl: U8<5, { -1 }> = u << Shift::<3>;
    let u_shr: U8<5, 5> = u >> Shift::<3>;
    let u_neg_shl: U8<5, 5> = u << Shift::<-3>;
    let u_neg_shr: U8<5, { -1 }> = u >> Shift::<-3>;
    assert_eq!(u_shl.raw(), 19);
    assert_eq!(u_shr.raw(), 19);
    assert_eq!(u_neg_shl, u_shr);
    assert_eq!(u_neg_shr, u_shl);

    let i = I16::<6, 4, false>::new(-13).unwrap();
    let i_shl: I16<6, 1, false> = i << Shift::<3>;
    let i_shr: I16<6, 7, false> = i >> Shift::<3>;
    assert_eq!(i_shl.raw(), -13);
    assert_eq!(i_shr.raw(), -13);
    assert_eq!(i_shl.into_f64(), i.into_f64() * 8.0);
    assert_eq!(i_shr.into_f64(), i.into_f64() / 8.0);

    let z: Isize<8, 0, true> = Isize::<8, 4, true>::new(-42).unwrap() << Shift::<4>;
    let z2: Usize<8, 4> = Usize::<8, 0>::new(42).unwrap() >> Shift::<4>;
    assert_eq!(z.raw(), -42);
    assert_eq!(z2.raw(), 42);
}

#[test]
fn signed_shift_arithmetic() {
    // Exercise two's-complement shift add/sub across Z0, N1, sign crossings, and extremes
    macro_rules! check_shifts {
        ($(($s0:expr, $s1:expr)),+ $(,)?) => {
            $(
                check_mul(I8::<2, { $s0 }>::new(1).unwrap(), I8::<2, { $s1 }>::new(1).unwrap());
                check_div(I8::<2, { $s0 }>::new(1).unwrap(), I8::<2, { $s1 }>::new(1).unwrap());
            )+
        };
    }
    check_shifts!(
        (0, 0), (0, 1), (0, -1), (1, 0), (-1, 0),
        (1, -1), (-1, 1), (-1, -1), (2, -2), (-2, 2),
        (3, -3), (2, -3), (-3, 2), (-2, -3), (7, -8), (-8, 7),
        (127, -128), (-128, 127), (-128, -128), (149, 106), (149, -106),
    );
}
