use core::ops::Div;

use super::*;

macro_rules! div_lhs_bound {
    (@rhs_wider, $b:literal, $f:literal; $T0:ident) => {
        concat!($b, " <= ", doc_w!($T0))
    };
    (@$other:ident, $b:literal, ""; $T0:ident) => {
        concat!($b, " < ", doc_w!($T0))
    };
    (@$other:ident, $b:literal, $f:literal; $T0:ident) => {
        concat!($b, " + ", $f, " <= ", doc_w!($T0))
    };
}

macro_rules! div_impl {
    (
        @$rel:ident;
        $I0:ident: $i0:ty, $U0:ident: $u0:ty, $Max0:tt;
        $I1:ident: $i1:ty, $U1:ident: $u1:ty, $Max1:tt =>
        $Io:ident: $io:ty, $Uo:ident: $uo:ty, $MaxOut:tt
    ) => {
        #[doc = concat!(
            "Divides `", stringify!($U0), "<B0, S0>` by `", stringify!($U1), "<B1, S1>`.\n\nRequires `B0 <= ",
            doc_w!($U0), "`, `B1 <= ", doc_w!($U1), "`, `S0` & `S1` in `-1024..=1087`, and `S0 - S1` in `-256..=255`."
        )]
        impl<const B0: u32, const B1: u32, const S0: i32, const S1: i32> Div<$U1<B1, S1>>
            for $U0<B0, S0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0>,
            U<B1>: Le<$Max1>,
            Shift<S0>: ToInt,
            Shift<S1>: ToInt,
            I<S0>: TSub<I<S1>>,
            Diff<I<S0>, I<S1>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($Uo), "<B0, S0 - S1>`")]
            type Output = <Diff<I<S0>, I<S1>> as FromShift>::Fp<$uo, B0, true>;
            fn div(self, rhs: $U1<B1, S1>) -> Self::Output {
                Num::div(self, rhs)
            }
        }

        #[doc = concat!(
            "Divides `", stringify!($I0), "<B0, S0, F0>` by `", stringify!($U1), "<B1, S1>`.\n\nRequires `B0 <= ",
            doc_w!($I0), "`, `B1 <= ", doc_w!($U1), "`, `S0` & `S1` in `-1024..=1087`, and `S0 - S1` in `-256..=255`."
        )]
        impl<const B0: u32, const B1: u32, const S0: i32, const S1: i32, const F0: bool>
            Div<$U1<B1, S1>> for $I0<B0, S0, F0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0>,
            U<B1>: Le<$Max1>,
            Shift<S0>: ToInt,
            Shift<S1>: ToInt,
            I<S0>: TSub<I<S1>>,
            Diff<I<S0>, I<S1>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<B0, S0 - S1, F0>`")]
            type Output = <Diff<I<S0>, I<S1>> as FromShift>::Fp<$io, B0, F0>;
            fn div(self, rhs: $U1<B1, S1>) -> Self::Output {
                Num::div(self, rhs)
            }
        }

        #[doc = concat!(
            "Divides `", stringify!($U0), "<B0, S0>` by `", stringify!($I1), "<B1, S1, F1>`.\n\nRequires `",
            div_lhs_bound!(@$rel, "B0", ""; $U0), "`, `B1 <= ", doc_w!($I1),
            "`, `S0` & `S1` in `-1024..=1087`, and `S0 - S1` in `-256..=255`."
        )]
        impl<const B0: u32, const B1: u32, const S0: i32, const S1: i32, const F1: bool>
            Div<$I1<B1, S1, F1>> for $U0<B0, S0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0> + Inc,
            U<B1>: Le<$Max1>,
            Shift<S0>: ToInt,
            Shift<S1>: ToInt,
            I<S0>: TSub<I<S1>>,
            Inc1<U<B0>>: FromBits + Le<$MaxOut>,
            Diff<I<S0>, I<S1>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<B0 + 1, S0 - S1, false>`")]
            type Output = <Inc1<U<B0>> as FromBits>::Fp<$io, Diff<I<S0>, I<S1>>, false>;
            fn div(self, rhs: $I1<B1, S1, F1>) -> Self::Output {
                Num::div(self, rhs)
            }
        }

        #[doc = concat!(
            "Divides `", stringify!($I0), "<B0, S0, F0>` by `", stringify!($I1), "<B1, S1, F1>`.\n\nRequires `",
            div_lhs_bound!(@$rel, "B0", "F0"; $I0), "`, `B1 <= ", doc_w!($I1),
            "`, `S0` & `S1` in `-1024..=1087`, and `S0 - S1` in `-256..=255`."
        )]
        impl<
            const B0: u32,
            const B1: u32,
            const S0: i32,
            const S1: i32,
            const F0: bool,
            const F1: bool,
        > Div<$I1<B1, S1, F1>> for $I0<B0, S0, F0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0> + Inc,
            U<B1>: Le<$Max1>,
            Bool<F0>: ToBool,
            Shift<S0>: ToInt,
            Shift<S1>: ToInt,
            I<S0>: TSub<I<S1>>,
            <TB<F0> as TBool>::IncIf<U<B0>>: FromBits + Le<$MaxOut>,
            Diff<I<S0>, I<S1>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<B0 + F0, S0 - S1, false>`")]
            type Output = <<TB<F0> as TBool>::IncIf<U<B0>> as FromBits>::Fp<
                $io,
                Diff<I<S0>, I<S1>>,
                false,
            >;
            fn div(self, rhs: $I1<B1, S1, F1>) -> Self::Output {
                Num::div(self, rhs)
            }
        }
    };
}

macro_rules! div_int_impl {
    (
        @$rel:ident;
        $I0:ident: $i0:ty, $U0:ident: $u0:ty, $Max0:tt;
        $I1:ident: $i1:ty, $U1:ident: $u1:ty, $Max1:tt =>
        $Io:ident: $io:ty, $Uo:ident: $uo:ty, $MaxOut:tt
    ) => {
        #[doc = concat!(
            "Divides `", stringify!($U0), "<B, S>` by `", stringify!($u1), "`.\n\nRequires `B <= ",
            doc_w!($U0), "`."
        )]
        impl<const B: u32, const S: i32> Div<$u1> for $U0<B, S>
        where
            Bits<B>: ToInt,
            U<B>: Le<$Max0>,
        {
            #[doc = concat!("`Output = ", stringify!($Uo), "<B, S>`")]
            type Output = $Uo<B, S>;
            fn div(self, rhs: $u1) -> Self::Output {
                Num::div(self, rhs)
            }
        }

        #[doc = concat!(
            "Divides `", stringify!($I0), "<B, S, F>` by `", stringify!($u1), "`.\n\nRequires `B <= ",
            doc_w!($I0), "`."
        )]
        impl<const B: u32, const S: i32, const F: bool> Div<$u1> for $I0<B, S, F>
        where
            Bits<B>: ToInt,
            U<B>: Le<$Max0>,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<B, S, F>`")]
            type Output = $Io<B, S, F>;
            fn div(self, rhs: $u1) -> Self::Output {
                Num::div(self, rhs)
            }
        }

        #[doc = concat!(
            "Divides `", stringify!($U0), "<B, S>` by `", stringify!($i1), "`.\n\nRequires `",
            div_lhs_bound!(@$rel, "B", ""; $U0), "`."
        )]
        impl<const B: u32, const S: i32> Div<$i1> for $U0<B, S>
        where
            Bits<B>: ToInt,
            U<B>: Le<$Max0> + Inc,
            Inc1<U<B>>: FromBits + Le<$MaxOut>,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<B + 1, S, false>`")]
            type Output = <Inc1<U<B>> as FromBits>::FpConstShift<$io, S, false>;
            fn div(self, rhs: $i1) -> Self::Output {
                Num::div(self, rhs)
            }
        }

        #[doc = concat!(
            "Divides `", stringify!($I0), "<B, S, F>` by `", stringify!($i1), "`.\n\nRequires `",
            div_lhs_bound!(@$rel, "B", "F"; $I0), "`."
        )]
        impl<const B: u32, const S: i32, const F: bool> Div<$i1> for $I0<B, S, F>
        where
            Bits<B>: ToInt,
            Bool<F>: ToBool,
            U<B>: Le<$Max0> + Inc,
            <TB<F> as TBool>::IncIf<U<B>>: FromBits + Le<$MaxOut>,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<B + F, S, false>`")]
            type Output = <<TB<F> as TBool>::IncIf<U<B>> as FromBits>::FpConstShift<$io, S, false>;
            fn div(self, rhs: $i1) -> Self::Output {
                Num::div(self, rhs)
            }
        }

        #[doc = concat!(
            "Divides `", stringify!($u1), "` by `", stringify!($U0), "<B, S>`.\n\nRequires `B <= ",
            doc_w!($U0), "` and `S` in `-255..=256`."
        )]
        impl<const B: u32, const S: i32> Div<$U0<B, S>> for $u1
        where
            Bits<B>: ToInt,
            U<B>: Le<$Max0>,
            Shift<S>: ToInt,
            Z0: TSub<I<S>>,
            Diff<Z0, I<S>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($Uo), "<", doc_w!($U1), ", -S>`")]
            type Output = <$Max1 as FromBits>::Fp<$uo, Diff<Z0, I<S>>, true>;
            fn div(self, rhs: $U0<B, S>) -> Self::Output {
                Num::div(self, rhs)
            }
        }

        #[doc = concat!(
            "Divides `", stringify!($i1), "` by `", stringify!($U0), "<B, S>`.\n\nRequires `B <= ",
            doc_w!($U0), "` and `S` in `-255..=256`."
        )]
        impl<const B: u32, const S: i32> Div<$U0<B, S>> for $i1
        where
            Bits<B>: ToInt,
            U<B>: Le<$Max0>,
            Shift<S>: ToInt,
            Z0: TSub<I<S>>,
            Diff<Z0, I<S>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<", doc_w!($I1), ", -S, true>`")]
            type Output = <$Max1 as FromBits>::Fp<$io, Diff<Z0, I<S>>, true>;
            fn div(self, rhs: $U0<B, S>) -> Self::Output {
                Num::div(self, rhs)
            }
        }
    };
}

macro_rules! div_int_signed_fp_impl {
    (
        $I0:ident: $i0:ty, $U0:ident: $u0:ty, $Max0:tt;
        $I1:ident: $i1:ty, $U1:ident: $u1:ty, $Max1:tt
    ) => {
        #[doc = concat!(
            "Divides `", stringify!($u1), "` by `", stringify!($I0), "<B, S, F>`.\n\nRequires `B <= ",
            doc_w!($I0), "` and `S` in `-255..=256`."
        )]
        impl<const B: u32, const S: i32, const F: bool> Div<$I0<B, S, F>> for $u1
        where
            Bits<B>: ToInt,
            U<B>: Le<$Max0>,
            Shift<S>: ToInt,
            Z0: TSub<I<S>>,
            Diff<Z0, I<S>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($I0), "<", doc_wp1!($U1), ", -S, false>`")]
            type Output = <inc_p!($Max1) as FromBits>::Fp<$i0, Diff<Z0, I<S>>, false>;
            fn div(self, rhs: $I0<B, S, F>) -> Self::Output {
                Num::div(self, rhs)
            }
        }

        #[doc = concat!(
            "Divides `", stringify!($i1), "` by `", stringify!($I0), "<B, S, F>`.\n\nRequires `B <= ",
            doc_w!($I0), "` and `S` in `-255..=256`."
        )]
        impl<const B: u32, const S: i32, const F: bool> Div<$I0<B, S, F>> for $i1
        where
            Bits<B>: ToInt,
            U<B>: Le<$Max0>,
            Shift<S>: ToInt,
            Z0: TSub<I<S>>,
            Diff<Z0, I<S>>: FromShift,
        {
            #[doc = concat!("`Output = ", stringify!($I0), "<", doc_wp1!($I1), ", -S, false>`")]
            type Output = <inc_p!($Max1) as FromBits>::Fp<$i0, Diff<Z0, I<S>>, false>;
            fn div(self, rhs: $I0<B, S, F>) -> Self::Output {
                Num::div(self, rhs)
            }
        }
    };
}

for_op_pairs!(div_impl);
for_op_pairs!(div_int_impl);
for_wider_fp_int_pairs!(div_int_signed_fp_impl);
