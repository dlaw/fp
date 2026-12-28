#![cfg(feature = "typenum")]

use core::ops::{Add, Div, Mul, Neg, Sub};
use fp::*;

fn check_add<A: Num + Add<B, Output = O>, B: Num, O: Num>(a: A, b: B)
where
    O::Raw: TryFrom<A::Raw> + TryFrom<B::Raw>,
{
    let x = a + b;
    let y: O = Num::add(a, b);
    assert_eq!(x, y);
    let mixed = A::SIGNED != B::SIGNED;
    let eff_a = A::BITS + (mixed && !A::SIGNED) as u32;
    let eff_b = B::BITS + (mixed && !B::SIGNED) as u32;
    assert_eq!(O::BITS, eff_a.max(eff_b) + 1);
    assert_eq!(O::SHIFT, A::SHIFT);
    assert_eq!(O::SIGNED, A::SIGNED || B::SIGNED);
    assert_eq!(
        O::FULL,
        !O::SIGNED || (!mixed && A::BITS == B::BITS && A::FULL && B::FULL)
    );
}

fn check_sub<A: Num + Sub<B, Output = O>, B: Num, O: Num>(a: A, b: B)
where
    O::Raw: TryFrom<A::Raw> + TryFrom<B::Raw>,
{
    let x = a - b;
    let y: O = Num::sub(a, b);
    assert_eq!(x, y);
    let mixed = A::SIGNED != B::SIGNED;
    let eff_a = A::BITS + (mixed && !A::SIGNED) as u32;
    let eff_b = B::BITS + (mixed && !B::SIGNED) as u32;
    assert_eq!(O::BITS, eff_a.max(eff_b) + 1);
    assert_eq!(O::SHIFT, A::SHIFT);
    assert!(O::SIGNED);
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
    check_add(I8::<7, 0, true>::MIN, U8::<6, 0>::MAX);
    check_add(I8::<7, 0, false>::MIN, U8::<0, 0>::ZERO);
    check_add(U8::<6, 0>::MAX, I8::<7, 0, true>::MAX);
    check_add(U8::<0, 0>::ZERO, I8::<0, 0, true>::ZERO);
    check_add(Usize::<12, 0>::MAX, Isize::<13, 0, true>::MIN);
    check_add(I128::<127, 41>::MIN, U128::<126, 41>::MAX);
    check_add(U8::<7, 0>::MAX, U8::<7, 0>::MAX);
    check_add(U128::<3, 41>::MAX, U128::<127, 41>::MAX);
    check_sub(U8::<7, 5>::ZERO, U8::<7, 5>::MAX);
    check_sub(I16::<0, { -3 }>::ZERO, I16::<15, { -3 }>::MIN);
    check_sub(I8::<7, 5, true>::MIN, U8::<6, 5>::MAX);
    check_sub(U8::<6, 5>::MAX, I8::<7, 5, true>::MIN);
    check_sub(Isize::<13, 0, true>::MIN, Usize::<12, 0>::MAX);
    check_sub(U128::<126, 41>::MAX, I128::<127, 41>::MIN);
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
