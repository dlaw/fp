#![cfg(feature = "typenum")]

mod common;

use common::probe;
use core::ops::{Add, Div, Mul, Neg, Sub};
use fp::*;

macro_rules! check_i8_pair {
    ($b0:literal, $b1:literal) => {
        let (b0, b1): (u32, u32) = ($b0, $b1);
        assert_eq!(probe!(I8<$b0, 0>, I8<$b1, 0>, A: Add<B>), b0.max(b1) < 8);
        assert_eq!(probe!(U8<$b0, 0>, U8<$b1, 0>, A: Add<B>), b0.max(b1) < 8);
        assert_eq!(probe!(I8<$b0, 0>, U8<$b1, 0>, A: Add<B>), b0.max(b1 + 1) < 8);
        assert_eq!(probe!(U8<$b0, 0>, I8<$b1, 0>, A: Add<B>), (b0 + 1).max(b1) < 8);
        assert_eq!(probe!(U8<$b0, 0>, U8<$b1, 0>, A: Sub<B>), b0.max(b1) < 8);
        assert_eq!(probe!(I8<$b0, 0>, I8<$b1, 0>, A: Sub<B>), b0.max(b1) < 8);
        assert_eq!(probe!(I8<$b0, 0>, U8<$b1, 0>, A: Sub<B>), b0.max(b1 + 1) < 8);
        assert_eq!(probe!(U8<$b0, 0>, I8<$b1, 0>, A: Sub<B>), (b0 + 1).max(b1) < 8);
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
fn operator_boundary_bounds() {
    // Exhaustive 0..=8 x 0..=8 consistency check against Num's const bit-width bounds
    check_i8_matrix!(0, 1, 2, 3, 4, 5, 6, 7, 8);

    // Out-of-range bits, shift mismatch, and shift-table boundaries (-256..=255)
    assert!(!probe!(I8<4, 0>, I8<4, 1>, A: Add<B>));
    assert!(!probe!(I8<4, 0>, I8<9, 0>, A: Div<B>));
    assert!(!probe!(I8<9, 0>, U8<4, 0>, A: Div<B>));
    assert!(!probe!(I8<9, 0, false>, (), A: Neg));
    assert!(!probe!(I8<9, 0, false>, I8<0, 0, false>, A: Mul<B>));
    assert!(!probe!(I8<0, 0, false>, I8<9, 0, false>, A: Mul<B>));
    assert!(probe!(I8<0, 128>, I8<8, 127>, A: Mul<B>));       // shift 255
    assert!(!probe!(I8<0, 128>, I8<8, 128>, A: Mul<B>));      // shift 256
    assert!(probe!(I8<4, { -128 }>, I8<4, 128>, A: Div<B>));  // shift -256
    assert!(!probe!(I8<4, { -128 }>, I8<4, 129>, A: Div<B>)); // shift -257
}
