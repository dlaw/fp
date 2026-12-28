#![doc(hidden)]

use core::marker::PhantomData;

use crate::*;

// Minimal self-contained type-level two's-complement binary integers:
// `Z0` = 0 (...0000), `N1` = -1 (...1111), `Int<U, B>` = 2*U + B
// (canonical form forbids `Int<Z0, Bit0>` and `Int<N1, Bit1>`).
pub struct Bit0;
pub struct Bit1;
pub struct Z0;
pub struct N1;
pub struct Int<U, B>(PhantomData<(U, B)>);

pub struct Less;
pub struct Equal;
pub struct Greater;

// Type-level booleans (used for FULL).
pub struct False;
pub struct True;
pub struct Bool<const F: bool>;

pub trait Norm<B> {
    type Out;
}
impl Norm<Bit0> for Z0 { type Out = Z0; }
impl Norm<Bit1> for Z0 { type Out = Int<Z0, Bit1>; }
impl Norm<Bit0> for N1 { type Out = Int<N1, Bit0>; }
impl Norm<Bit1> for N1 { type Out = N1; }
impl<U, X, B> Norm<B> for Int<U, X> { type Out = Int<Int<U, X>, B>; }

pub trait Not {
    type Out;
}
impl Not for Z0 { type Out = N1; }
impl Not for N1 { type Out = Z0; }
impl<U: Not> Not for Int<U, Bit0> { type Out = Int<U::Out, Bit1>; }
impl<U: Not> Not for Int<U, Bit1> { type Out = Int<U::Out, Bit0>; }

pub trait Inc {
    type Out;
}
impl Inc for Z0 { type Out = Int<Z0, Bit1>; }
impl Inc for N1 { type Out = Z0; }
impl<U: Norm<Bit1>> Inc for Int<U, Bit0> { type Out = U::Out; }
impl<U: Inc> Inc for Int<U, Bit1> { type Out = Int<U::Out, Bit0>; }

// Saturating decrement for non-negative integers: max(x - 1, 0).
pub trait DecSat {
    type Out;
}
impl DecSat for Z0 { type Out = Z0; }
impl<U: Norm<Bit0>> DecSat for Int<U, Bit1> { type Out = U::Out; }
impl<U: DecSat> DecSat for Int<U, Bit0> { type Out = Int<U::Out, Bit1>; }

pub trait TBool {
    type And<R: TBool>: TBool;
    type IncIf<B: Inc>;
    type IncUnless<B: Inc>;
    type DecSatUnless<B: DecSat>;
    type FpConstShift<T: FpType, B: FromBits, const S: i32>: Num<Raw = T>;
}
impl TBool for False {
    type And<R: TBool> = False;
    type IncIf<B: Inc> = B;
    type IncUnless<B: Inc> = B::Out;
    type DecSatUnless<B: DecSat> = B::Out;
    type FpConstShift<T: FpType, B: FromBits, const S: i32> = B::FpConstShift<T, S, false>;
}
impl TBool for True {
    type And<R: TBool> = R;
    type IncIf<B: Inc> = B::Out;
    type IncUnless<B: Inc> = B;
    type DecSatUnless<B: DecSat> = B;
    type FpConstShift<T: FpType, B: FromBits, const S: i32> = B::FpConstShift<T, S, true>;
}

pub trait ToBool {
    type Out: TBool;
}
impl ToBool for Bool<false> { type Out = False; }
impl ToBool for Bool<true> { type Out = True; }

pub trait TAdd<Rhs> {
    type Out;
}
impl<X> TAdd<X> for Z0 { type Out = X; }
impl TAdd<Z0> for N1 { type Out = N1; }
impl TAdd<N1> for N1 { type Out = Int<N1, Bit0>; }
impl<U: TAdd<N1>> TAdd<Int<U, Bit0>> for N1 { type Out = Int<U::Out, Bit1>; }
impl<U: Norm<Bit0>> TAdd<Int<U, Bit1>> for N1 { type Out = U::Out; }
impl<U, B> TAdd<Z0> for Int<U, B> { type Out = Int<U, B>; }
impl<U: TAdd<N1>> TAdd<N1> for Int<U, Bit0> { type Out = Int<U::Out, Bit1>; }
impl<U: Norm<Bit0>> TAdd<N1> for Int<U, Bit1> { type Out = U::Out; }
impl<A: TAdd<B>, B> TAdd<Int<B, Bit0>> for Int<A, Bit0> where A::Out: Norm<Bit0> { type Out = <A::Out as Norm<Bit0>>::Out; }
impl<A: TAdd<B>, B> TAdd<Int<B, Bit1>> for Int<A, Bit0> where A::Out: Norm<Bit1> { type Out = <A::Out as Norm<Bit1>>::Out; }
impl<A: TAdd<B>, B> TAdd<Int<B, Bit0>> for Int<A, Bit1> where A::Out: Norm<Bit1> { type Out = <A::Out as Norm<Bit1>>::Out; }
impl<A: TAdd<B>, B> TAdd<Int<B, Bit1>> for Int<A, Bit1>
where
    A::Out: Inc,
    <A::Out as Inc>::Out: Norm<Bit0>,
{
    type Out = <<A::Out as Inc>::Out as Norm<Bit0>>::Out;
}

// A - B = (A + !B) + 1 in two's complement.
pub trait TSub<Rhs> {
    type Out;
}
impl<A: TAdd<B::Out>, B: Not> TSub<B> for A
where
    A::Out: Inc,
{
    type Out = <A::Out as Inc>::Out;
}

// Two's-complement signed ordering & max.
pub trait Ord {
    type Tie<E: Ord>: Ord;
    type Max<A, B>;
    type IsEq: TBool;
}
impl Ord for Less { type Tie<E: Ord> = Less; type Max<A, B> = B; type IsEq = False; }
impl Ord for Equal { type Tie<E: Ord> = E; type Max<A, B> = A; type IsEq = True; }
impl Ord for Greater { type Tie<E: Ord> = Greater; type Max<A, B> = A; type IsEq = False; }

pub trait Cmp<Rhs> {
    type Out: Ord;
}
impl Cmp<Z0> for Z0 { type Out = Equal; }
impl Cmp<N1> for N1 { type Out = Equal; }
impl Cmp<Z0> for N1 { type Out = Less; }
impl Cmp<N1> for Z0 { type Out = Greater; }
impl<U> Cmp<Int<U, Bit0>> for Z0 where Z0: Cmp<U> { type Out = <Z0 as Cmp<U>>::Out; }
impl<U> Cmp<Int<U, Bit1>> for Z0 where Z0: Cmp<U> { type Out = <<Z0 as Cmp<U>>::Out as Ord>::Tie<Less>; }
impl<U> Cmp<Int<U, Bit0>> for N1 where N1: Cmp<U> { type Out = <<N1 as Cmp<U>>::Out as Ord>::Tie<Greater>; }
impl<U> Cmp<Int<U, Bit1>> for N1 where N1: Cmp<U> { type Out = <N1 as Cmp<U>>::Out; }
impl<U: Cmp<Z0>> Cmp<Z0> for Int<U, Bit0> { type Out = U::Out; }
impl<U: Cmp<Z0>> Cmp<Z0> for Int<U, Bit1> { type Out = <U::Out as Ord>::Tie<Greater>; }
impl<U: Cmp<N1>> Cmp<N1> for Int<U, Bit0> { type Out = <U::Out as Ord>::Tie<Less>; }
impl<U: Cmp<N1>> Cmp<N1> for Int<U, Bit1> { type Out = U::Out; }
impl<A: Cmp<B>, B> Cmp<Int<B, Bit0>> for Int<A, Bit0> { type Out = A::Out; }
impl<A: Cmp<B>, B> Cmp<Int<B, Bit1>> for Int<A, Bit1> { type Out = A::Out; }
impl<A: Cmp<B>, B> Cmp<Int<B, Bit1>> for Int<A, Bit0> { type Out = <A::Out as Ord>::Tie<Less>; }
impl<A: Cmp<B>, B> Cmp<Int<B, Bit0>> for Int<A, Bit1> { type Out = <A::Out as Ord>::Tie<Greater>; }

pub trait IsLe {}
impl IsLe for Less {}
impl IsLe for Equal {}

pub trait Le<Rhs> {}
impl<A: Cmp<B>, B> Le<B> for A where A::Out: IsLe {}

type P1 = Int<Z0, Bit1>;
type P2 = Int<P1, Bit0>;
type P4 = Int<P2, Bit0>;
type P8 = Int<P4, Bit0>;
type P9 = Int<P4, Bit1>;
type P16 = Int<P8, Bit0>;
type P17 = Int<P8, Bit1>;
type P32 = Int<P16, Bit0>;
type P33 = Int<P16, Bit1>;
type P64 = Int<P32, Bit0>;
type P65 = Int<P32, Bit1>;
type P128 = Int<P64, Bit0>;

#[cfg(target_pointer_width = "16")]
type Psize = P16;
#[cfg(target_pointer_width = "32")]
type Psize = P32;
#[cfg(target_pointer_width = "64")]
type Psize = P64;

pub struct Bits<const B: u32>;
/// Compile-time bit shift amount for `<<` and `>>` operations on fixed-point types.
///
/// Shifting left (`x << Shift::<N>`) subtracts `N` from `SHIFT` (multiplying by `2^N`), and
/// shifting right (`x >> Shift::<N>`) adds `N` to `SHIFT` (dividing by `2^N`), leaving `BITS`,
/// `FULL`, and the underlying raw value unchanged.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Shift<const N: i32>;

#[doc(hidden)]
pub trait ToInt {
    type Out;
}
pub trait FpType: Sized {
    type Fp<const B: u32, const S: i32, const F: bool>: Num<Raw = Self>;
}
pub trait FromShift {
    type Fp<T: FpType, const B: u32, const F: bool>: Num<Raw = T>;
}
pub trait FromBits {
    type FpConstShift<T: FpType, const S: i32, const F: bool>: Num<Raw = T>;
    type Fp<T: FpType, S: FromShift, const F: bool>: Num<Raw = T>;
}

type U<const B: u32> = <Bits<B> as ToInt>::Out;
type I<const S: i32> = <Shift<S> as ToInt>::Out;
type TB<const F: bool> = <Bool<F> as ToBool>::Out;
type Inc1<A> = <A as Inc>::Out;
type Sum<A, B> = <A as TAdd<B>>::Out;
type Diff<A, B> = <A as TSub<B>>::Out;
type Max<A, B> = <<A as Cmp<B>>::Out as Ord>::Max<A, B>;
type IsEq<A, B> = <<A as Cmp<B>>::Out as Ord>::IsEq;
type And<A, B> = <A as TBool>::And<B>;

macro_rules! doc_w {
    (I8) => { "8" }; (U8) => { "8" };
    (I16) => { "16" }; (U16) => { "16" };
    (I32) => { "32" }; (U32) => { "32" };
    (I64) => { "64" }; (U64) => { "64" };
    (I128) => { "128" }; (U128) => { "128" };
    (Isize) => { "isize::BITS" }; (Usize) => { "usize::BITS" };
}

macro_rules! doc_wm1 {
    (I8) => { "7" }; (U8) => { "7" };
    (I16) => { "15" }; (U16) => { "15" };
    (I32) => { "31" }; (U32) => { "31" };
    (I64) => { "63" }; (U64) => { "63" };
    (I128) => { "127" }; (U128) => { "127" };
    (Isize) => { "isize::BITS - 1" }; (Usize) => { "usize::BITS - 1" };
}

macro_rules! doc_wm2 {
    (I8) => { "6" }; (U8) => { "6" };
    (I16) => { "14" }; (U16) => { "14" };
    (I32) => { "30" }; (U32) => { "30" };
    (I64) => { "62" }; (U64) => { "62" };
    (I128) => { "126" }; (U128) => { "126" };
    (Isize) => { "isize::BITS - 2" }; (Usize) => { "usize::BITS - 2" };
}

macro_rules! doc_wp1 {
    (I8) => { "9" }; (U8) => { "9" };
    (I16) => { "17" }; (U16) => { "17" };
    (I32) => { "33" }; (U32) => { "33" };
    (I64) => { "65" }; (U64) => { "65" };
    (I128) => { "129" }; (U128) => { "129" };
    (Isize) => { "isize::BITS + 1" }; (Usize) => { "usize::BITS + 1" };
}

macro_rules! inc_p {
    (P8) => { P9 };
    (P16) => { P17 };
    (P32) => { P33 };
    (P64) => { P65 };
}

macro_rules! width_diff {
    (P16, P8) => { "8" };
    (P32, P8) => { "24" };
    (P32, P16) => { "16" };
    (P64, P8) => { "56" };
    (P64, P16) => { "48" };
    (P64, P32) => { "32" };
    (P128, P8) => { "120" };
    (P128, P16) => { "112" };
    (P128, P32) => { "96" };
    (P128, P64) => { "64" };
}

macro_rules! for_single_types {
    ($cb:ident) => {
        $cb!(
            I8: i8, U8: u8, P8;
            I16: i16, U16: u16, P16;
            I32: i32, U32: u32, P32;
            I64: i64, U64: u64, P64;
            I128: i128, U128: u128, P128;
            Isize: isize, Usize: usize, Psize;
        );
    };
}

macro_rules! fp_type_impl {
    ($($I:ident: $i:ty, $U:ident: $u:ty, $MaxT:tt);* $(;)?) => {
        $(
            impl FpType for $i {
                type Fp<const B: u32, const S: i32, const F: bool> = $I<B, S, F>;
            }
            impl FpType for $u {
                type Fp<const B: u32, const S: i32, const F: bool> = $U<B, S>;
            }
        )*
    };
}
for_single_types!(fp_type_impl);

macro_rules! for_fixed_widths {
    ($m:ident, $cb:ident) => {
        $m!(
            $cb;
            (I8: i8, U8: u8, P8),
            (I16: i16, U16: u16, P16),
            (I32: i32, U32: u32, P32),
            (I64: i64, U64: u64, P64),
            (I128: i128, U128: u128, P128),
        );
    };
}

// Emit all ordered pairs `(lhs, rhs) => max(lhs, rhs)` tagged with `@same`,
// `@lhs_wider`, or `@rhs_wider` from an ascending width list.
macro_rules! op_pair_matrix {
    ($cb:ident;) => {};
    ($cb:ident; $h:tt $(, $t:tt)* $(,)?) => {
        op_pair_matrix!(@call $cb; @same; $h, $h => $h);
        $(
            op_pair_matrix!(@call $cb; @rhs_wider; $h, $t => $t);
            op_pair_matrix!(@call $cb; @lhs_wider; $t, $h => $t);
        )*
        op_pair_matrix!($cb; $($t),*);
    };
    (@call $cb:ident; @$rel:ident; ($I0:ident: $i0:ty, $U0:ident: $u0:ty, $M0:tt), ($I1:ident: $i1:ty, $U1:ident: $u1:ty, $M1:tt) => ($Io:ident: $io:ty, $Uo:ident: $uo:ty, $Mo:tt)) => {
        $cb!(@$rel; $I0: $i0, $U0: $u0, $M0; $I1: $i1, $U1: $u1, $M1 => $Io: $io, $Uo: $uo, $Mo);
    };
}

// Emit all strictly-ordered pairs `(wide, narrow)` from an ascending width list.
macro_rules! op_wider_pairs {
    ($cb:ident;) => {};
    ($cb:ident; $h:tt $(, $t:tt)* $(,)?) => {
        $(
            op_wider_pairs!(@call $cb; $t, $h);
        )*
        op_wider_pairs!($cb; $($t),*);
    };
    (@call $cb:ident; ($I0:ident: $i0:ty, $U0:ident: $u0:ty, $M0:tt), ($I1:ident: $i1:ty, $U1:ident: $u1:ty, $M1:tt)) => {
        $cb!($I0: $i0, $U0: $u0, $M0; $I1: $i1, $U1: $u1, $M1);
    };
}

macro_rules! for_op_pairs {
    ($cb:ident) => {
        for_fixed_widths!(op_pair_matrix, $cb);
        $cb!(@same; Isize: isize, Usize: usize, Psize; Isize: isize, Usize: usize, Psize => Isize: isize, Usize: usize, Psize);
    };
}

macro_rules! for_wider_fp_int_pairs {
    ($cb:ident) => {
        for_fixed_widths!(op_wider_pairs, $cb);
    };
}

mod tables;
mod add_sub;
mod mul;
mod div;
mod shift;
mod int;
mod float;
