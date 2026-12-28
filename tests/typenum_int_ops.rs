#![cfg(feature = "typenum")]

mod common;

use common::probe;
use core::ops::{Add, Div, Mul, Sub};
use fp::*;

#[test]
fn int_ops_arithmetic() {
    // Add (fp + int and int + fp, signed/unsigned, mixed, FULL preservation)
    let u_add: U16<15, 0> = U16::<14, 0>::MAX + u8::MAX;
    assert_eq!(u_add, Num::add(U16::<14, 0>::MAX, u8::MAX));
    let u_add_rev: U16<15, 0> = u8::MAX + U16::<14, 0>::MAX;
    assert_eq!(u_add_rev, u_add);

    let i_add_full: I16<9, 0, true> = I16::<8, 0, true>::MIN + i8::MIN;
    assert_eq!(i_add_full, Num::add(I16::<8, 0, true>::MIN, i8::MIN));
    let i_add_full_rev: I16<9, 0, true> = i8::MIN + I16::<8, 0, true>::MIN;
    assert_eq!(i_add_full_rev, i_add_full);

    let i_add_sym: I16<9, 0, false> = I16::<8, 0, false>::MIN + i8::MIN;
    assert_eq!(i_add_sym, Num::add(I16::<8, 0, false>::MIN, i8::MIN));
    let i_add_asym: I16<11, 0, false> = I16::<10, 0, true>::MIN + i8::MIN;
    assert_eq!(i_add_asym, Num::add(I16::<10, 0, true>::MIN, i8::MIN));

    let iu_add: I16<10, 0, false> = I16::<8, 0, true>::MIN + u8::MAX;
    assert_eq!(iu_add, Num::add(I16::<8, 0, true>::MIN, u8::MAX));
    let ui_add: I16<10, 0, false> = u8::MAX + I16::<8, 0, true>::MIN;
    assert_eq!(ui_add, iu_add);

    let ufp_i_add: I16<16, 0, false> = U16::<14, 0>::MAX + i8::MIN;
    assert_eq!(ufp_i_add, Num::add(U16::<14, 0>::MAX, i8::MIN));
    let i_ufp_add: I16<16, 0, false> = i8::MIN + U16::<14, 0>::MAX;
    assert_eq!(i_ufp_add, ufp_i_add);

    let wide_add: U128<128, 0> = U128::<127, 0>::MAX + u64::MAX;
    assert_eq!(wide_add, Num::add(U128::<127, 0>::MAX, u64::MAX));

    // Sub (fp - int and int - fp, all 4 signedness combinations)
    let u_sub: I16<10, 0, false> = U16::<9, 0>::ZERO - u8::MAX;
    assert_eq!(u_sub, Num::sub(U16::<9, 0>::ZERO, u8::MAX));
    let u_sub_rev: I16<10, 0, false> = u8::MAX - U16::<9, 0>::MAX;
    assert_eq!(u_sub_rev, Num::sub(u8::MAX, U16::<9, 0>::MAX));

    let i_sub: I16<9, 0, false> = I16::<8, 0, true>::MIN - i8::MAX;
    assert_eq!(i_sub, Num::sub(I16::<8, 0, true>::MIN, i8::MAX));
    let i_sub_rev: I16<9, 0, false> = i8::MIN - I16::<8, 0, true>::MAX;
    assert_eq!(i_sub_rev, Num::sub(i8::MIN, I16::<8, 0, true>::MAX));

    let iu_sub: I16<10, 0, false> = I16::<8, 0, true>::MIN - u8::MAX;
    assert_eq!(iu_sub, Num::sub(I16::<8, 0, true>::MIN, u8::MAX));
    let ui_sub: I16<10, 0, false> = u8::MAX - I16::<8, 0, true>::MIN;
    assert_eq!(ui_sub, Num::sub(u8::MAX, I16::<8, 0, true>::MIN));

    let ufp_i_sub: I16<16, 0, false> = U16::<14, 0>::MAX - i8::MIN;
    assert_eq!(ufp_i_sub, Num::sub(U16::<14, 0>::MAX, i8::MIN));
    let i_ufp_sub: I16<16, 0, false> = i8::MIN - U16::<14, 0>::MAX;
    assert_eq!(i_ufp_sub, Num::sub(i8::MIN, U16::<14, 0>::MAX));

    // Mul (fp * int and int * fp, arbitrary shift, FULL = false bit saving, B = 0 same/narrower)
    let u_mul: U16<16, 1000> = U16::<8, 1000>::MAX * u8::MAX;
    assert_eq!(u_mul, Num::mul(U16::<8, 1000>::MAX, u8::MAX));
    let u_mul_rev: U16<16, 1000> = u8::MAX * U16::<8, 1000>::MAX;
    assert_eq!(u_mul_rev, u_mul);

    let iu_mul: I16<16, -500, false> = I16::<8, -500, true>::MIN * u8::MAX;
    assert_eq!(iu_mul, Num::mul(I16::<8, -500, true>::MIN, u8::MAX));
    let ui_mul: I16<16, -500, false> = u8::MAX * I16::<8, -500, true>::MIN;
    assert_eq!(ui_mul, iu_mul);

    let ufp_i_mul: I16<16, 4, false> = U16::<8, 4>::MAX * i8::MIN;
    assert_eq!(ufp_i_mul, Num::mul(U16::<8, 4>::MAX, i8::MIN));
    let i_ufp_mul: I16<16, 4, false> = i8::MIN * U16::<8, 4>::MAX;
    assert_eq!(i_ufp_mul, ufp_i_mul);

    let i_mul_full: I16<16, 3, false> = I16::<8, 3, true>::MIN * i8::MIN;
    assert_eq!(i_mul_full, Num::mul(I16::<8, 3, true>::MIN, i8::MIN));
    let i_mul_sym: I16<16, 3, false> = I16::<9, 3, false>::MIN * i8::MIN;
    assert_eq!(i_mul_sym, Num::mul(I16::<9, 3, false>::MIN, i8::MIN));
    let i_mul_sym_rev: I16<16, 3, false> = i8::MIN * I16::<9, 3, false>::MIN;
    assert_eq!(i_mul_sym_rev, i_mul_sym);

    let zero_mul_same: U8<8, 5> = U8::<0, 5>::ZERO * u8::MAX;
    assert_eq!(zero_mul_same.raw(), 0);
    let zero_mul_narrow: U16<16, 5> = U8::<0, 5>::ZERO * u16::MAX;
    assert_eq!(zero_mul_narrow.raw(), 0);
    let one_sym_mul: I8<8, 5, false> = I8::<1, 5, false>::ZERO * i8::MIN;
    assert_eq!(one_sym_mul.raw(), 0);
    let size_mul: Usize<{ usize::BITS }, 2> = Usize::<0, 2>::ZERO * usize::MAX;
    assert_eq!(size_mul.raw(), 0);

    // Div: fp / int (arbitrary shift, all widths, can_hit_min_neg1)
    let u_div_same: U8<8, 1000> = U8::<8, 1000>::MAX / 5u8;
    assert_eq!(u_div_same, Num::div(U8::<8, 1000>::MAX, 5u8));
    let u_div_wide: U16<8, -500> = U8::<8, -500>::MAX / 5u16;
    assert_eq!(u_div_wide, Num::div(U8::<8, -500>::MAX, 5u16));
    let i_div_u_min: I8<8, 3, true> = I8::<8, 3, true>::MIN / 128u8;
    assert_eq!(i_div_u_min.raw(), -1);
    let i_div_u_zero: I8<8, 3, true> = I8::<8, 3, true>::MIN / 129u8;
    assert_eq!(i_div_u_zero.raw(), 0);
    let u_div_i: I8<8, 2, false> = U8::<7, 2>::MAX / -1i8;
    assert_eq!(u_div_i.raw(), -127);
    let u_div_i_wide: I16<9, 2, false> = U8::<8, 2>::MAX / -1i16;
    assert_eq!(u_div_i_wide.raw(), -255);
    let i_div_i_sym: I8<8, 2, false> = I8::<8, 2, false>::MIN / -1i8;
    assert_eq!(i_div_i_sym.raw(), 127);
    let i_div_i_wide: I16<9, 2, false> = I8::<8, 2, true>::MIN / -1i16;
    assert_eq!(i_div_i_wide.raw(), 128);
    let size_div: Isize<12, 4, true> = Isize::<12, 4, true>::MIN / 2usize;
    assert_eq!(size_div, Num::div(Isize::<12, 4, true>::MIN, 2usize));

    // Div: int / fp (shift negated, all 4 signedness combinations)
    let int_div_u_same: U8<8, -3> = u8::MAX / U8::<4, 3>::new(5).unwrap();
    assert_eq!(int_div_u_same, Num::div(u8::MAX, U8::<4, 3>::new(5).unwrap()));
    let int_div_u_wider_fp: U16<8, 4> = u8::MAX / U16::<12, -4>::new(5).unwrap();
    assert_eq!(int_div_u_wider_fp, Num::div(u8::MAX, U16::<12, -4>::new(5).unwrap()));
    let int_div_u_wider_int: U16<16, -2> = u16::MAX / U8::<8, 2>::new(255).unwrap();
    assert_eq!(int_div_u_wider_int, Num::div(u16::MAX, U8::<8, 2>::new(255).unwrap()));
    let sint_div_u_min: I8<8, 0, true> = i8::MIN / U8::<8, 0>::new(128).unwrap();
    assert_eq!(sint_div_u_min.raw(), -1);
    let uint_div_i: I16<9, -2, false> = u8::MAX / I16::<8, 2, true>::new(-1).unwrap();
    assert_eq!(uint_div_i.raw(), -255);
    let sint_div_i: I16<9, 5, false> = i8::MIN / I16::<8, -5, true>::new(-1).unwrap();
    assert_eq!(sint_div_i.raw(), 128);
    let size_int_div: Usize<{ usize::BITS }, -3> = 100usize / Usize::<8, 3>::new(5).unwrap();
    assert_eq!(size_int_div.raw(), 20);
}

#[test]
fn int_ops_bounds() {
    // Add / Sub require S == 0 and W_fp > W_int with bit-width headroom
    assert!(probe!(U16<15, 0>, u8, A: Add<B>));
    assert!(!probe!(U16<16, 0>, u8, A: Add<B>));
    assert!(!probe!(U16<15, 1>, u8, A: Add<B>));
    assert!(!probe!(U8<0, 0>, u8, A: Add<B>));
    assert!(!probe!(U8<0, 0>, u16, A: Add<B>));
    assert!(probe!(u8, U16<15, 0>, A: Add<B>));
    assert!(!probe!(u8, U16<16, 0>, A: Add<B>));
    assert!(probe!(I16<15, 0>, u8, A: Add<B>));
    assert!(!probe!(I16<16, 0>, u8, A: Add<B>));
    assert!(probe!(U16<14, 0>, i8, A: Add<B>));
    assert!(!probe!(U16<15, 0>, i8, A: Add<B>));
    assert!(probe!(i8, U16<14, 0>, A: Sub<B>));
    assert!(!probe!(i8, U16<15, 0>, A: Sub<B>));
    assert!(!probe!(Usize<4, 0>, usize, A: Add<B>));
    assert!(!probe!(Usize<4, 0>, u8, A: Add<B>));

    // Mul bounds
    assert!(probe!(U16<8, 1000>, u8, A: Mul<B>));
    assert!(!probe!(U16<9, 1000>, u8, A: Mul<B>));
    assert!(probe!(u8, U16<8, 1000>, A: Mul<B>));
    assert!(!probe!(u8, U16<9, 1000>, A: Mul<B>));
    assert!(probe!(I16<8, 0, true>, i8, A: Mul<B>));
    assert!(!probe!(I16<9, 0, true>, i8, A: Mul<B>));
    assert!(probe!(I16<9, 0, false>, i8, A: Mul<B>));
    assert!(!probe!(I16<10, 0, false>, i8, A: Mul<B>));
    assert!(probe!(U8<0, 0>, u8, A: Mul<B>));
    assert!(!probe!(U8<1, 0>, u8, A: Mul<B>));
    assert!(probe!(I8<1, 0, false>, i8, A: Mul<B>));
    assert!(!probe!(I8<2, 0, false>, i8, A: Mul<B>));
    assert!(!probe!(Usize<4, 0>, u8, A: Mul<B>));

    // Div bounds: fp / int
    assert!(probe!(U8<8, 1000>, u8, A: Div<B>));
    assert!(!probe!(U8<9, 1000>, u8, A: Div<B>));
    assert!(probe!(I8<8, 1000, true>, u8, A: Div<B>));
    assert!(!probe!(I8<9, 1000, true>, u8, A: Div<B>));
    assert!(probe!(U8<7, 0>, i8, A: Div<B>));
    assert!(!probe!(U8<8, 0>, i8, A: Div<B>));
    assert!(probe!(U8<8, 0>, i16, A: Div<B>));
    assert!(probe!(I8<7, 0, true>, i8, A: Div<B>));
    assert!(!probe!(I8<8, 0, true>, i8, A: Div<B>));
    assert!(probe!(I8<8, 0, false>, i8, A: Div<B>));
    assert!(probe!(I8<8, 0, true>, i16, A: Div<B>));

    // Div bounds: int / fp (shift -S in -256..=255, signed divisor needs W_fp > W_int)
    assert!(probe!(u8, U8<8, 256>, A: Div<B>));
    assert!(!probe!(u8, U8<8, 257>, A: Div<B>));
    assert!(probe!(u8, U8<8, { -255 }>, A: Div<B>));
    assert!(!probe!(u8, U8<8, { -256 }>, A: Div<B>));
    assert!(!probe!(u8, U8<9, 0>, A: Div<B>));
    assert!(probe!(i8, U8<8, 0>, A: Div<B>));
    assert!(probe!(u8, I16<16, 0, true>, A: Div<B>));
    assert!(probe!(i8, I16<16, 0, true>, A: Div<B>));
    assert!(!probe!(u8, I8<8, 0, true>, A: Div<B>));
    assert!(!probe!(i8, I8<8, 0, true>, A: Div<B>));
    assert!(!probe!(i16, I8<8, 0, true>, A: Div<B>));
    assert!(!probe!(u8, Usize<4, 0>, A: Div<B>));
}
