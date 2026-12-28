use crate::Num;

const fn max_u32(a: u32, b: u32) -> u32 {
    if a > b { a } else { b }
}

/// Compile-time range and scaling properties of a fixed-point type.
#[derive(Clone, Copy)]
pub(crate) struct Layout {
    bits: u32,
    shift: i32,
    signed: bool,
    full: bool,
}

impl Layout {
    pub(crate) const fn of<T: Num>() -> Self {
        Self {
            bits: T::BITS,
            shift: T::SHIFT,
            signed: T::SIGNED,
            full: T::FULL,
        }
    }

    const fn as_signed(self) -> Self {
        if self.signed {
            self
        } else {
            Self {
                bits: self.bits + 1,
                shift: self.shift,
                signed: true,
                full: false,
            }
        }
    }

    pub(crate) const fn assert_same_shift(self, other: Self) {
        assert!(self.shift == other.shift, "shifts must match");
    }

    pub(crate) const fn shift_to(self, dst: Self) -> u32 {
        assert!(
            dst.shift >= self.shift,
            "destination shift must be >= source shift"
        );
        (dst.shift - self.shift) as u32
    }

    /// Returns whether every value of `self` fits in `dst` (ignoring `shift`).
    pub(crate) const fn fits_bits(self, dst: Self) -> bool {
        if self.signed && !dst.signed {
            return false;
        }
        let src = if dst.signed { self.as_signed() } else { self };
        dst.bits >= src.bits + (src.full && !dst.full) as u32
    }

    /// Asserts that every value of `self` fits in `dst` with matching `shift`.
    pub(crate) const fn assert_fits(self, dst: Self) {
        self.assert_same_shift(dst);
        assert!(dst.signed || !self.signed, "output type must be signed");
        assert!(self.fits_bits(dst), "output type too narrow");
    }

    pub(crate) const fn with_shift(self, shift: i32) -> Self {
        Self { shift, ..self }
    }

    pub(crate) const fn raw_shl(self, n: u32) -> Self {
        Self {
            bits: self.bits + n,
            shift: self.shift + n as i32,
            signed: self.signed,
            full: self.full,
        }
    }

    pub(crate) const fn truncate(self, n: u32) -> Self {
        Self {
            bits: max_u32(self.bits.saturating_sub(n), (self.signed && n > 0) as u32),
            shift: self.shift - n as i32,
            signed: self.signed,
            // Arithmetic right shift of negative numbers rounds toward -inf
            full: self.full || n > 0,
        }
    }

    pub(crate) const fn add(self, other: Self) -> Self {
        self.assert_same_shift(other);
        let signed = self.signed || other.signed;
        let a_bits = self.bits + (!self.signed && other.signed) as u32;
        let b_bits = other.bits + (self.signed && !other.signed) as u32;
        Self {
            bits: max_u32(a_bits, b_bits) + 1,
            shift: self.shift,
            signed,
            full: !signed
                || (self.signed
                    && other.signed
                    && self.bits == other.bits
                    && self.full
                    && other.full),
        }
    }

    pub(crate) const fn sub(self, other: Self) -> Self {
        self.assert_same_shift(other);
        let a_bits = self.bits + (!self.signed && other.signed) as u32;
        let b_bits = other.bits + (self.signed && !other.signed) as u32;
        Self {
            bits: max_u32(a_bits, b_bits) + 1,
            shift: self.shift,
            signed: true,
            full: false,
        }
    }

    pub(crate) const fn neg(self) -> Self {
        Self {
            bits: self.bits + self.full as u32,
            shift: self.shift,
            signed: true,
            full: false,
        }
    }

    pub(crate) const fn mul(self, other: Self) -> Self {
        let signed = self.signed || other.signed;
        let save_bit = (self.signed && other.signed && !(self.full && other.full)) as u32;
        Self {
            bits: (self.bits + other.bits).saturating_sub(save_bit),
            shift: self.shift + other.shift,
            signed,
            full: !signed,
        }
    }

    pub(crate) const fn div(self, other: Self) -> Self {
        Self {
            bits: self.bits + (other.signed && self.full) as u32,
            shift: self.shift - other.shift,
            signed: self.signed || other.signed,
            full: !other.signed && self.full,
        }
    }

    /// Whether `self / other` can produce `-1` via `raw::MIN / 2^(W - 1)` when `other`
    /// overflows `raw`.
    pub(crate) const fn can_hit_min_neg1(self, other: Self, raw: Self) -> bool {
        self.signed && self.full && !other.signed && self.bits == raw.bits && other.bits >= raw.bits
    }
}
