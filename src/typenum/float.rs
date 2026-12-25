use super::*;

macro_rules! from_float_pair {
    (
        $I:ident, $U:ident, $MaxT:ty;
        $Float:ident, $into_fn:ident, $UMaxBits:ty, $IMaxBits:ty,
        $MinShift:ty, $MaxShift:ty, $MaxExp:ty,
        $u_max_str:literal, $i_max_str:literal,
        $min_shift_str:literal, $max_shift_str:literal, $max_exp_str:literal
    ) => {
        #[doc = concat!(
            "Converts `", stringify!($U), "<B, S>` to `", stringify!($Float), "`.\n\n",
            "Requires `B <= ", $u_max_str, "`, `",
            $min_shift_str, " <= S <= ", $max_shift_str, "`, and `B - S <= ", $max_exp_str, "`."
        )]
        impl<const B: u32, const S: i32> From<$U<B, S>> for $Float
        where
            Bits<B>: ToInt,
            Shift<S>: ToInt,
            U<B>: Le<$MaxT> + Le<$UMaxBits> + TSub<I<S>>,
            $MinShift: Le<I<S>>,
            I<S>: Le<$MaxShift>,
            Diff<U<B>, I<S>>: Le<$MaxExp>,
        {
            fn from(val: $U<B, S>) -> $Float {
                val.$into_fn()
            }
        }

        #[doc = concat!(
            "Converts `", stringify!($I), "<B, S, F>` to `", stringify!($Float), "`.\n\n",
            "Requires `B <= ", $i_max_str, "`, `",
            $min_shift_str, " <= S <= ", $max_shift_str, "`, and `B - !F - S <= ", $max_exp_str, "`."
        )]
        impl<const B: u32, const S: i32, const F: bool> From<$I<B, S, F>> for $Float
        where
            Bits<B>: ToInt,
            Shift<S>: ToInt,
            Bool<F>: ToBool,
            U<B>: Le<$MaxT> + Le<$IMaxBits> + TSub<I<S>>,
            $MinShift: Le<I<S>>,
            I<S>: Le<$MaxShift>,
            Diff<U<B>, I<S>>: Le<<TB<F> as TBool>::IncUnless<$MaxExp>>,
        {
            fn from(val: $I<B, S, F>) -> $Float {
                val.$into_fn()
            }
        }
    };
}

macro_rules! from_float_types {
    ($($I:ident, $U:ident, $MaxT:ty, $u32_max:literal, $i32_max:literal, $u64_max:literal, $i64_max:literal);* $(;)?) => {
        $(
            from_float_pair!(
                $I, $U, $MaxT;
                f32, into_f32, U<24>, U<25>, I<{ -127 }>, I<149>, P128,
                $u32_max, $i32_max, "-127", "149", "128"
            );
            from_float_pair!(
                $I, $U, $MaxT;
                f64, into_f64, U<53>, U<54>, I<{ -1023 }>, I<1074>, I<1024>,
                $u64_max, $i64_max, "-1023", "1074", "1024"
            );
        )*
    };
}

from_float_types!(
    I8, U8, P8, "8", "8", "8", "8";
    I16, U16, P16, "16", "16", "16", "16";
    I32, U32, P32, "24", "25", "32", "32";
    I64, U64, P64, "24", "25", "53", "54";
    I128, U128, P128, "24", "25", "53", "54";
    Isize, Usize, Psize, "min(usize::BITS, 24)", "min(isize::BITS, 25)", "min(usize::BITS, 53)", "min(isize::BITS, 54)";
);
