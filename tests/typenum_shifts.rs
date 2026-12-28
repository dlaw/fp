#![cfg(feature = "typenum")]

mod common;

use common::probe;
use fp::*;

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
fn shift_bounds() {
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
