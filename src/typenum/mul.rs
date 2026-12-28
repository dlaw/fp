use core::ops::Mul;

use super::*;

macro_rules! mul_req {
    (@same; $T0:ident, $T1:ident, $To:ident) => {
        concat!(
            "Requires `B0 + B1 <= ", doc_w!($To),
            "`, `S0` & `S1` in `-1024..=1087`, and `S0 + S1` in `-256..=255`."
        )
    };
    (@lhs_wider; $T0:ident, $T1:ident, $To:ident) => {
        concat!(
            "Requires `B1 <= ", doc_w!($T1), "`, `B0 + B1 <= ", doc_w!($To),
            "`, `S0` & `S1` in `-1024..=1087`, and `S0 + S1` in `-256..=255`."
        )
    };
    (@rhs_wider; $T0:ident, $T1:ident, $To:ident) => {
        concat!(
            "Requires `B0 <= ", doc_w!($T0), "`, `B0 + B1 <= ", doc_w!($To),
            "`, `S0` & `S1` in `-1024..=1087`, and `S0 + S1` in `-256..=255`."
        )
    };
}

macro_rules! mul_impl {
    (
        @$rel:ident;
        $I0:ident: $i0:ty, $U0:ident: $u0:ty, $Max0:tt;
        $I1:ident: $i1:ty, $U1:ident: $u1:ty, $Max1:tt =>
        $Io:ident: $io:ty, $Uo:ident: $uo:ty, $MaxOut:tt
    ) => {
        #[doc = concat!(
            "Multiplies `", stringify!($U0), "<B0, S0>` by `", stringify!($U1), "<B1, S1>`.\n\n",
            mul_req!(@$rel; $U0, $U1, $Uo)
        )]
        impl<const B0: u32, const B1: u32, const S0: i32, const S1: i32> Mul<$U1<B1, S1>>
            for $U0<B0, S0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            Shift<S0>: ToInt,
            Shift<S1>: ToInt,
            U<B0>: Le<$Max0> + TAdd<U<B1>>,
            U<B1>: Le<$Max1>,
            I<S0>: TAdd<I<S1>>,
            Sum<U<B0>, U<B1>>: FromBits + Le<$MaxOut>,
            Sum<I<S0>, I<S1>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($Uo), "<B0 + B1, S0 + S1>`")]
            type Output = <Sum<U<B0>, U<B1>> as FromBits>::Fp<$uo, Sum<I<S0>, I<S1>>, true>;
            fn mul(self, rhs: $U1<B1, S1>) -> Self::Output {
                Num::mul(self, rhs)
            }
        }

        #[doc = concat!(
            "Multiplies `", stringify!($I0), "<B0, S0, F0>` by `", stringify!($U1), "<B1, S1>`.\n\n",
            mul_req!(@$rel; $I0, $U1, $Io)
        )]
        impl<const B0: u32, const B1: u32, const S0: i32, const S1: i32, const F0: bool>
            Mul<$U1<B1, S1>> for $I0<B0, S0, F0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            Shift<S0>: ToInt,
            Shift<S1>: ToInt,
            U<B0>: Le<$Max0> + TAdd<U<B1>>,
            U<B1>: Le<$Max1>,
            I<S0>: TAdd<I<S1>>,
            Sum<U<B0>, U<B1>>: FromBits + Le<$MaxOut>,
            Sum<I<S0>, I<S1>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<B0 + B1, S0 + S1, false>`")]
            type Output = <Sum<U<B0>, U<B1>> as FromBits>::Fp<$io, Sum<I<S0>, I<S1>>, false>;
            fn mul(self, rhs: $U1<B1, S1>) -> Self::Output {
                Num::mul(self, rhs)
            }
        }

        #[doc = concat!(
            "Multiplies `", stringify!($U0), "<B0, S0>` by `", stringify!($I1), "<B1, S1, F1>`.\n\n",
            mul_req!(@$rel; $U0, $I1, $Io)
        )]
        impl<const B0: u32, const B1: u32, const S0: i32, const S1: i32, const F1: bool>
            Mul<$I1<B1, S1, F1>> for $U0<B0, S0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            Shift<S0>: ToInt,
            Shift<S1>: ToInt,
            U<B0>: Le<$Max0> + TAdd<U<B1>>,
            U<B1>: Le<$Max1>,
            I<S0>: TAdd<I<S1>>,
            Sum<U<B0>, U<B1>>: FromBits + Le<$MaxOut>,
            Sum<I<S0>, I<S1>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<B0 + B1, S0 + S1, false>`")]
            type Output = <Sum<U<B0>, U<B1>> as FromBits>::Fp<$io, Sum<I<S0>, I<S1>>, false>;
            fn mul(self, rhs: $I1<B1, S1, F1>) -> Self::Output {
                Num::mul(self, rhs)
            }
        }

        #[doc = concat!(
            "Multiplies `", stringify!($I0), "<B0, S0, F0>` by `", stringify!($I1), "<B1, S1, F1>`.\n\nRequires `B0 <= ",
            doc_w!($I0), "`, `B1 <= ", doc_w!($I1), "`, `B0 + B1 - !(F0 && F1) <= ",
            doc_w!($Io), "`, `S0` & `S1` in `-1024..=1087`, and `S0 + S1` in `-256..=255`."
        )]
        impl<
            const B0: u32,
            const B1: u32,
            const S0: i32,
            const S1: i32,
            const F0: bool,
            const F1: bool,
        > Mul<$I1<B1, S1, F1>> for $I0<B0, S0, F0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0> + TAdd<U<B1>>,
            U<B1>: Le<$Max1>,
            Sum<U<B0>, U<B1>>: DecSat,
            Bool<F0>: ToBool,
            Bool<F1>: ToBool,
            Shift<S0>: ToInt,
            Shift<S1>: ToInt,
            I<S0>: TAdd<I<S1>>,
            <And<TB<F0>, TB<F1>> as TBool>::DecSatUnless<Sum<U<B0>, U<B1>>>:
                FromBits + Le<$MaxOut>,
            Sum<I<S0>, I<S1>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<B0 + B1 - !(F0 && F1), S0 + S1, false>`")]
            type Output =
                <<And<TB<F0>, TB<F1>> as TBool>::DecSatUnless<Sum<U<B0>, U<B1>>> as FromBits>::Fp<
                    $io,
                    Sum<I<S0>, I<S1>>,
                    false,
                >;
            fn mul(self, rhs: $I1<B1, S1, F1>) -> Self::Output {
                Num::mul(self, rhs)
            }
        }
    };
}

macro_rules! mul_int_req {
    (@lhs_wider, plain; $M0:tt, $M1:tt) => {
        concat!("Requires `B <= ", width_diff!($M0, $M1), "`.")
    };
    (@$other:ident, plain; $M0:tt, $M1:tt) => {
        "Requires `B == 0`."
    };
    (@lhs_wider, signed; $M0:tt, $M1:tt) => {
        concat!("Requires `B <= ", width_diff!($M0, $M1), " + !F`.")
    };
    (@$other:ident, signed; $M0:tt, $M1:tt) => {
        "Requires `B <= !F`."
    };
}

macro_rules! mul_int_out_bits {
    (@lhs_wider; $T1:ident) => { concat!("B + ", doc_w!($T1)) };
    (@$other:ident; $T1:ident) => { doc_w!($T1) };
}

macro_rules! sym_mul_int {
    (
        fp = $FpTy:ty, fp_doc = $fp_doc:expr,
        int = $IntTy:ty,
        params = [$($g:tt)*],
        req = $req:expr,
        out_doc = $out_doc:expr,
        out = $Out:ty,
        where [$($w:tt)*]
    ) => {
        #[doc = concat!("Multiplies `", $fp_doc, "` by `", stringify!($IntTy), "`.\n\n", $req)]
        impl<$($g)*> Mul<$IntTy> for $FpTy where $($w)* {
            #[doc = $out_doc]
            type Output = $Out;
            fn mul(self, rhs: $IntTy) -> Self::Output {
                Num::mul(self, rhs)
            }
        }

        #[doc = concat!("Multiplies `", stringify!($IntTy), "` by `", $fp_doc, "`.\n\n", $req)]
        impl<$($g)*> Mul<$FpTy> for $IntTy where $($w)* {
            #[doc = $out_doc]
            type Output = $Out;
            fn mul(self, rhs: $FpTy) -> Self::Output {
                Num::mul(self, rhs)
            }
        }
    };
}

macro_rules! mul_int_impl {
    (
        @$rel:ident;
        $I0:ident: $i0:ty, $U0:ident: $u0:ty, $Max0:tt;
        $I1:ident: $i1:ty, $U1:ident: $u1:ty, $Max1:tt =>
        $Io:ident: $io:ty, $Uo:ident: $uo:ty, $MaxOut:tt
    ) => {
        sym_mul_int!(
            fp = $U0<B, S>, fp_doc = concat!(stringify!($U0), "<B, S>"),
            int = $u1,
            params = [const B: u32, const S: i32],
            req = mul_int_req!(@$rel, plain; $Max0, $Max1),
            out_doc = concat!("`Output = ", stringify!($Uo), "<", mul_int_out_bits!(@$rel; $U1), ", S>`"),
            out = <Sum<U<B>, $Max1> as FromBits>::FpConstShift<$uo, S, true>,
            where [
                Bits<B>: ToInt,
                U<B>: TAdd<$Max1>,
                Sum<U<B>, $Max1>: FromBits + Le<$MaxOut>,
            ]
        );

        sym_mul_int!(
            fp = $I0<B, S, F>, fp_doc = concat!(stringify!($I0), "<B, S, F>"),
            int = $u1,
            params = [const B: u32, const S: i32, const F: bool],
            req = mul_int_req!(@$rel, plain; $Max0, $Max1),
            out_doc = concat!("`Output = ", stringify!($Io), "<", mul_int_out_bits!(@$rel; $U1), ", S, false>`"),
            out = <Sum<U<B>, $Max1> as FromBits>::FpConstShift<$io, S, false>,
            where [
                Bits<B>: ToInt,
                U<B>: TAdd<$Max1>,
                Sum<U<B>, $Max1>: FromBits + Le<$MaxOut>,
            ]
        );

        sym_mul_int!(
            fp = $U0<B, S>, fp_doc = concat!(stringify!($U0), "<B, S>"),
            int = $i1,
            params = [const B: u32, const S: i32],
            req = mul_int_req!(@$rel, plain; $Max0, $Max1),
            out_doc = concat!("`Output = ", stringify!($Io), "<", mul_int_out_bits!(@$rel; $I1), ", S, false>`"),
            out = <Sum<U<B>, $Max1> as FromBits>::FpConstShift<$io, S, false>,
            where [
                Bits<B>: ToInt,
                U<B>: TAdd<$Max1>,
                Sum<U<B>, $Max1>: FromBits + Le<$MaxOut>,
            ]
        );

        sym_mul_int!(
            fp = $I0<B, S, F>, fp_doc = concat!(stringify!($I0), "<B, S, F>"),
            int = $i1,
            params = [const B: u32, const S: i32, const F: bool],
            req = mul_int_req!(@$rel, signed; $Max0, $Max1),
            out_doc = concat!("`Output = ", stringify!($Io), "<B + ", doc_w!($I1), " - !F, S, false>`"),
            out = <<TB<F> as TBool>::DecSatUnless<Sum<U<B>, $Max1>> as FromBits>::FpConstShift<$io, S, false>,
            where [
                Bits<B>: ToInt,
                Bool<F>: ToBool,
                U<B>: TAdd<$Max1>,
                Sum<U<B>, $Max1>: DecSat,
                <TB<F> as TBool>::DecSatUnless<Sum<U<B>, $Max1>>: FromBits + Le<$MaxOut>,
            ]
        );
    };
}

for_op_pairs!(mul_impl);
for_op_pairs!(mul_int_impl);
