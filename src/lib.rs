//! This crate provides fixed-point arithmetic with _statically verified_
//! overflow safety and bit shift correctness.
//!
//! Fixed-point arithmetic represents fractional values as integers with an
//! implicit bit shift. For example, the decimal number 2.375 (in base 2:
//! 10.011) could be represented in fixed-point as the integer `0b10011`
//! (decimal 19) with an implicit bit shift of 3. It is the programmer's
//! responsibility to keep track of the bit shifts used within a program,
//! ensure they are consistent with each other, and avoid any overflows.
//!
//! In contrast, floating-point numbers automatically adjust the "bit shift"
//! (i.e. the exponent) to provide the largest possible resolution which will
//! not overflow. They are easy to use, and they do the right thing most of the
//! time. However, they can cause subtle rounding bugs which are famously
//! difficult to identify and prevent. In the words of Professor Gerald
//! Sussman, "Nothing brings fear to my heart more than a floating-point
//! number."
//!
//! This crate uses the Rust type system to provide fixed-point numbers with
//! compile-time bit shift checking and overflow protection. Each fixed-point
//! type has const generic parameters describing its precise bit layout. Each
//! arithmetic operation is implemented with an output type which correctly
//! reflects the bounds and shift of the result. For example, the result of
//! multiplying a 10-bit number (shifted by 2) and a 12-bit number (shifted by
//! 3) is a 22-bit number (shifted by 5).
//!
//! # Features
//!
//! ## The `Num` trait
//!
//! The trait [`Num`] represents any fixed-point number stored as a
//! two's-complement integer. The associated type of the raw value storing the
//! bits is [`Num::Raw`]. The bit layout is described by four associated
//! constants:
//! 1. `BITS`: the total number of bits used to represent the number.
//! 2. `SHIFT`: the number of those bits which represent the fractional part of
//!    the number (may be negative or greater than `BITS`).
//! 3. `SIGNED`: whether the number is interpreted as two's-complement signed or
//!    unsigned.
//! 4. `FULL`: for signed numbers, whether the minimum representable
//!    two's-complement value (`-2^(BITS - 1)`) is allowed. For unsigned
//!    numbers, always `true`.
//!
//! Most of the functionality of fixed-point types is implemented through the
//! [`Num`] trait rather than inherent methods on each struct.
//!
//! The [`Num`] trait is also implemented on all built-in integer types (with
//! `SHIFT = 0`, `BITS = T::BITS`, `FULL = true`), so fixed-point methods are
//! automatically available on integers (including integer literals).
//!
//! ## Fixed-point types
//!
//! The structs `Ixx<const BITS: u32, const SHIFT: i32, const FULL: bool = false>`
//! and `Uxx<const BITS: u32, const SHIFT: i32>` (`I8`/`U8` through `I128`/`U128`,
//! plus `Isize`/`Usize`) implement the [`Num`] trait for each integer width.
//! These are `#[repr(transparent)]` structs, each containing the corresponding
//! built-in integer type, with const generic parameters tracking the bit layout.
//!
//! ## Typenum-based built-in trait implementations
//!
//! When the `typenum` feature is enabled (it is enabled by default; disable it
//! with `default-features = false`), Rust's standard operator and conversion
//! traits (`+`, `-`, `*`, `/`, `<<`, `>>`, and `From`) are implemented on all
//! applicable fixed-point types. Bounds and output types are computed
//! automatically from the const generic parameters. All functionality enabled
//! by the `typenum` feature is also available by calling methods on [`Num`].
//!
//! The `typenum` trait implementations come with some trade-offs:
//! - **Compile time**: type-level arithmetic increases crate compilation time
//!   from about 0.2 seconds to about 1.5 seconds on a typical system.
//! - **Shift limits**: extreme shifts are not supported. Operands must have
//!   shifts in `-1024..=1087`, and arithmetic outputs must have shifts in
//!   `-256..=255`.
//! - **Arcane documentation**: the generated rustdocs expose unreadable internal
//!   type-level helpers. It is best to ignore the signature and bounds for these
//!   impls, instead referring to the human-readable summary text.
//! - **Impenetrable errors**: violating a trait bound (such as bit overflow or
//!   an out-of-range shift) produces complex trait-solver errors rather than
//!   the direct `const` assertion messages from [`Num`] methods.
//!
//! # Conversions
//!
//! ## Float to fixed-point
//!
//! - **Macro**: [`fp!`] converts a compile-time `f64` expression into any
//!   fixed-point struct and fails to compile if the value is out of range or
//!   `NaN`.
//! - **Traits**: [`TryFrom<f32>`] and [`TryFrom<f64>`] on all fixed-point
//!   structs (does not require `typenum`). Fallible (`Err(RangeError)` if out
//!   of range, including `±inf`, or `NaN`); may lose precision (truncates
//!   toward zero to the target type's LSB).
//! - **[`Num`] methods**:
//!   - [`Num::try_from_f32`] / [`Num::try_from_f64`]: same behavior as `TryFrom` —
//!     fallible (`Err(RangeError)` on out-of-range or `NaN`), may lose
//!     precision.
//!   - [`Num::from_f32_unchecked`] / [`Num::from_f64_unchecked`]: `unsafe`,
//!     infallible (no bounds check), may lose precision.
//!
//! All float-to-fixed conversions require `SHIFT` to be within the float's
//! representable shift range (`-127..=149` for `f32`, `-1023..=1074` for `f64`).
//!
//! ## Fixed-point to float
//!
//! - **Traits**: `From<FixedPoint>` for `f32` and `f64` (requires `typenum`).
//!   Infallible and lossless; only implemented when the fixed-point type can be
//!   represented exactly without truncation, underflow, or overflow.
//! - **[`Num`] methods**:
//!   - [`Num::into_f32`] / [`Num::into_f64`]: infallible and lossless. Enforces
//!     at compile time that every value is representable exactly.
//!   - [`Num::as_f32`] / [`Num::as_f64`]: infallible, works for any `BITS` and
//!     `SHIFT`, and may lose precision (rounds to nearest, underflows to `0.0`,
//!     or overflows to `±inf`).
//!
//! ## Integer to fixed-point
//!
//! - **Traits**: `From<Int>` for fixed-point structs (requires `typenum`).
//!   Infallible and lossless; implemented whenever `SHIFT >= 0` and every value
//!   of the integer fits in the destination fixed-point type (left-shifting by
//!   `SHIFT`).
//! - **[`Num`] methods**:
//!   - [`Num::from_fp`] / [`Num::into_fp`]: infallible and lossless; enforces
//!     at compile time that `SHIFT >= 0` and the full integer range fits.
//!   - [`Num::try_from_fp`] / [`Num::try_into_fp`]: fallible
//!     (`Err(RangeError)` if the runtime value does not fit) and lossless;
//!     enforces `SHIFT >= 0` at compile time.
//!   - [`Num::new`] (fallible) / [`Num::new_unchecked`] (`unsafe`): construct
//!     from a _raw_ scaled integer directly (`val * 2^-SHIFT`) rather than
//!     converting the integer's logical value.
//!
//! None of the logical conversions above lose precision; to convert an integer
//! into a type with `SHIFT < 0` by discarding low bits, first discard them with
//! [`Num::truncate`].
//!
//! ## Fixed-point to integer
//!
//! - **Traits**: `From<FixedPoint>` for built-in integers (requires `typenum`).
//!   Infallible and lossless; implemented whenever `SHIFT <= 0` and every value
//!   of the fixed-point type fits in the destination integer (left-shifting by
//!   `-SHIFT`).
//! - **[`Num`] methods**:
//!   - [`Num::into_fp`] / [`Num::from_fp`]: infallible and lossless; enforces
//!     at compile time that `SHIFT <= 0` and the full fixed-point range fits.
//!   - [`Num::try_into_fp`] / [`Num::try_from_fp`]: fallible
//!     (`Err(RangeError)` if the runtime value does not fit) and lossless;
//!     enforces `SHIFT <= 0` at compile time.
//!   - [`Num::raw`]: infallible, returns the underlying _raw_ scaled integer
//!     without adjusting for `SHIFT`.
//!
//! None of the logical conversions above truncate fractional bits; to convert a
//! type with `SHIFT > 0` to an integer (losing fractional precision), first
//! discard fractional bits with [`Num::truncate`] so `SHIFT <= 0`.
//!
//! # Arithmetic operations
//!
//! All arithmetic operations are available as methods on [`Num`] (with explicit
//! output types checked at compile time) and, with the `typenum` feature, as
//! standard Rust operators that infer the tightest output type, promote
//! cross-width fixed-size operands (`I8`..`I128`, `U8`..`U128`) to the wider
//! storage type, and accept built-in integer operands on either side (treated as
//! full-width with `SHIFT = 0`).
//!
//! ## Addition
//!
//! Available via [`Num::add`] and `+` (with `typenum`), for any combination of
//! signedness. Both operands must have the same `SHIFT`; the output has the
//! same `SHIFT` and `BITS = max(B0, B1) + 1` (with an unsigned operand
//! contributing `B + 1` effective bits when the output is signed). For signed
//! addition of two signed operands, `FULL = (B0 == B1) && F0 && F1`, since only
//! two equal-width `FULL = true` operands can reach `-2^max(B0, B1)`.
//!
//! ## Subtraction
//!
//! Available via [`Num::sub`] and `-` (with `typenum`), for any combination of
//! signedness. Both operands must have the same `SHIFT`. The output is always
//! signed with the same `SHIFT`, `FULL = false`, and `BITS = max(B0, B1) + 1`
//! (for mixed signed/unsigned operands, the unsigned operand contributes
//! `B + 1` effective bits).
//!
//! ## Unary negation
//!
//! Available via [`Num::neg`] and `-x` (with `typenum`). The output is always
//! signed with the same `SHIFT` and `FULL = false`:
//! - Unsigned `U<B, S>` produces `I<B + 1, S, false>` (1 extra bit for the
//!   sign).
//! - Signed `I<B, S, F>` produces `I<B + F, S, false>` (1 extra bit when
//!   `FULL = true` to represent `-MIN`; unchanged `BITS` when `FULL = false`).
//!
//! ## Multiplication
//!
//! Available via [`Num::mul`] and `*` (with `typenum`). Operands may have any
//! `SHIFT` and any combination of signedness; the output has `SHIFT = S0 + S1`
//! and is signed if either operand is signed:
//! - Unsigned × unsigned: `U<B0 + B1, S0 + S1>`.
//! - Mixed signed/unsigned: `I<B0 + B1, S0 + S1, false>`.
//! - Signed × signed: `I<B0 + B1 - !(F0 && F1), S0 + S1, false>` (saturating
//!   at 0 bits; saves 1 bit unless both operands have `FULL = true`).
//!
//! ## Division
//!
//! Available via [`Num::div`] and `/` (with `typenum`). Performs truncating
//! integer division (panics on divide by zero) for any `SHIFT` and any
//! combination of signedness, producing `SHIFT = S0 - S1`:
//! - Unsigned ÷ unsigned: `U<B0, S0 - S1>`.
//! - Signed ÷ unsigned: `I<B0, S0 - S1, F0>`.
//! - Unsigned ÷ signed: `I<B0 + 1, S0 - S1, false>`.
//! - Signed ÷ signed: `I<B0 + F0, S0 - S1, false>` (1 extra bit when
//!   `F0 = true` to handle `MIN / -1`).
//!
//! To retain additional fractional bits in the quotient, convert the dividend
//! to a type with a larger `SHIFT` using [`Num::into_fp`] before dividing.
//!
//! ## Bit shifts
//!
//! Bit shifts are available via [`Num::shl`], [`Num::shr`], and `<< Shift<N>` /
//! `>> Shift<N>` (with `typenum`). These are zero-cost type-level operations
//! that leave the raw bits, `BITS`, and `FULL` unchanged while adjusting
//! `SHIFT` (`SHIFT - N` for left shift, multiplying by `2^N`; `SHIFT + N` for
//! right shift, dividing by `2^N`). Shifts are lossless and `N` may be
//! negative.
//!
//! To adjust `SHIFT` while keeping the logical value unchanged (for example, to
//! align `SHIFT` before `+`/`-` or reduce `BITS` before converting to float or
//! integer), use [`Num::into_fp`] to increase `SHIFT` losslessly or
//! [`Num::truncate`] to decrease `SHIFT` by discarding the `N`
//! least-significant bits (`BITS - N`, clamped to `1` bit for signed non-zero
//! truncations with `FULL = true`).

#![no_std]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RangeError {
    /// Value is too negative for the target type
    TooSmall,
    /// Value is too large for the target type
    TooLarge,
    /// Floating-point input was NaN
    NotANumber,
}

impl core::fmt::Display for RangeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RangeError::TooSmall => f.write_str("value is too negative for the target type"),
            RangeError::TooLarge => f.write_str("value is too large for the target type"),
            RangeError::NotANumber => f.write_str("cannot convert NaN to fixed-point"),
        }
    }
}

impl core::error::Error for RangeError {}

// Definition of the Num trait
mod num;
pub use num::Num;

// Compile-time bit/shift layout calculations for Num
mod layout;

// Functions used for exact floating-point conversions
mod float;

// Implementation of the fixed-point types
mod fixed;
pub use fixed::{Isize, Usize, I128, I16, I32, I64, I8, U128, U16, U32, U64, U8};

// Implementation of the Num trait for built-in integer types
mod raw;

// Implementation of +, -, *, /, <<, >>, From for fixed-point types
// (Uses "typenum" type system tricks which are arcane and slow to compile)
#[cfg(feature = "typenum")]
pub mod typenum;
#[cfg(feature = "typenum")]
pub use typenum::Shift;

/// Converts a compile-time `f64` expression into a fixed-point value, failing
/// to compile if the value is out of range or `NaN`.
///
/// Accepts either an explicit type (including type aliases) or a bare
/// fixed-point type whose const generic parameters are inferred from context:
///
/// ```
/// use fp::*;
///
/// let a = fp!(I32<16, 8>, 3.5);
/// let b: U16<12, 4> = fp!(U16, 1.25);
/// const C: I8<8, 4, false> = fp!(I8<8, 4, false>, -2.5);
/// assert_eq!(a.raw(), 896);
/// assert_eq!(b.raw(), 20);
/// assert_eq!(C.raw(), -40);
/// ```
///
/// Out-of-range values fail at compile time even in runtime expressions:
///
/// ```compile_fail
/// use fp::*;
/// let _ = fp!(I8<8, 4>, 10.0);
/// ```
#[macro_export]
macro_rules! fp {
    ($($T:ident)::+, $val:expr $(,)?) => {
        $crate::fp!(@unwrap $($T)::+::try_from_f64($val))
    };
    (::$($T:ident)::+, $val:expr $(,)?) => {
        $crate::fp!(@unwrap ::$($T)::+::try_from_f64($val))
    };
    ($T:ty, $val:expr $(,)?) => {
        $crate::fp!(@unwrap <$T>::try_from_f64($val))
    };
    (@unwrap $res:expr) => {
        const {
            match $res {
                ::core::result::Result::Ok(v) => v,
                ::core::result::Result::Err($crate::RangeError::TooSmall) => {
                    ::core::panic!("value is too negative for the target fixed-point type")
                }
                ::core::result::Result::Err($crate::RangeError::TooLarge) => {
                    ::core::panic!("value is too large for the target fixed-point type")
                }
                ::core::result::Result::Err($crate::RangeError::NotANumber) => {
                    ::core::panic!("cannot convert NaN to fixed-point")
                }
            }
        }
    };
}
