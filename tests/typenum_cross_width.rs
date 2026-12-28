#![cfg(feature = "typenum")]

mod common;

use common::probe;
use core::ops::{Add, Div, Mul, Sub};
use fp::*;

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
    let ui_add: I16<10, 0, false> = U8::<8, 0>::MAX + I16::<8, 0, true>::MAX;
    assert_eq!(ui_add.raw(), 255 + 127);
    let iu_add: I16<10, 0, false> = I16::<8, 0, true>::MIN + U8::<8, 0>::MAX;
    assert_eq!(iu_add.raw(), -128 + 255);
    let iu_add_wide: I16<16, 2, false> = I8::<8, 2, true>::MIN + U16::<14, 2>::MAX;
    assert_eq!(iu_add_wide.raw(), -128 + 16383);
    let ui_add_wide: I16<16, 2, false> = U16::<14, 2>::MAX + I8::<8, 2, true>::MIN;
    assert_eq!(ui_add_wide, iu_add_wide);

    // Sub (both directions, signed/unsigned)
    let su: I16<9, 0, false> = U8::<8, 0>::ZERO - U16::<8, 0>::MAX;
    assert_eq!(su.raw(), -255);
    let su_rev: I16<9, 0, false> = U16::<8, 0>::ZERO - U8::<8, 0>::MAX;
    assert_eq!(su_rev.raw(), -255);
    let si: I16<16, 1, false> = I8::<8, 1, true>::MIN - I16::<15, 1, true>::MAX;
    assert_eq!(si.raw(), -128 - 16383);
    let siu: I16<10, 0, false> = I16::<8, 0, true>::MIN - U8::<8, 0>::MAX;
    assert_eq!(siu.raw(), -128 - 255);
    let sui: I16<10, 0, false> = U8::<8, 0>::MAX - I16::<8, 0, true>::MIN;
    assert_eq!(sui.raw(), 255 + 128);
    let siu_wide: I16<16, -2, false> = I8::<8, -2, true>::MIN - U16::<14, -2>::MAX;
    assert_eq!(siu_wide.raw(), -128 - 16383);
    let sui_wide: I16<16, -2, false> = U16::<14, -2>::MAX - I8::<8, -2, true>::MIN;
    assert_eq!(sui_wide.raw(), 16383 + 128);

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
fn cross_width_bounds() {
    // Narrow operand width enforced; no cross-width isize/usize
    assert!(probe!(U8<8, 0>, U16<15, 0>, A: Add<B>));
    assert!(!probe!(U8<8, 0>, U16<16, 0>, A: Add<B>));
    assert!(!probe!(U8<9, 0>, U16<4, 0>, A: Add<B>));
    assert!(!probe!(U16<4, 0>, U8<9, 0>, A: Add<B>));
    assert!(probe!(U8<8, 0>, I16<15, 0>, A: Add<B>));
    assert!(!probe!(U8<8, 0>, I16<16, 0>, A: Add<B>));
    assert!(probe!(I8<8, 0>, U16<14, 0>, A: Add<B>));
    assert!(!probe!(I8<8, 0>, U16<15, 0>, A: Add<B>));
    assert!(!probe!(I8<9, 0>, U16<4, 0>, A: Add<B>));
    assert!(!probe!(U8<9, 0>, I16<4, 0>, A: Sub<B>));
    assert!(probe!(U16<14, 0>, I8<8, 0>, A: Sub<B>));
    assert!(!probe!(U16<15, 0>, I8<8, 0>, A: Sub<B>));
    assert!(!probe!(U8<4, 0>, I8<4, 1>, A: Add<B>));
    assert!(!probe!(I8<4, 0>, U8<4, 1>, A: Sub<B>));
    assert!(!probe!(Usize<4, 0>, I8<4, 0>, A: Add<B>));
    assert!(probe!(U8<8, 0>, U16<8, 0>, A: Mul<B>));
    assert!(!probe!(U8<8, 0>, U16<9, 0>, A: Mul<B>));
    assert!(!probe!(U8<9, 0>, U16<0, 0>, A: Mul<B>));
    assert!(probe!(U8<8, 0>, I16<8, 0>, A: Div<B>));
    assert!(!probe!(U16<16, 0>, I8<8, 0>, A: Div<B>));
    assert!(!probe!(Usize<4, 0>, U8<4, 0>, A: Add<B>));
    assert!(!probe!(Isize<4, 0>, I16<4, 0>, A: Mul<B>));
}
