use core::ops::Div;

use super::*;

macro_rules! div_impl {
    (
        $I0:ident: $i0:ty, $U0:ident: $u0:ty, $Max0:ty, $iw0:literal, $uw0:literal;
        $I1:ident: $i1:ty, $U1:ident: $u1:ty, $Max1:ty, $iw1:literal, $uw1:literal =>
        $Io:ident: $io:ty, $Uo:ident: $uo:ty, $MaxOut:ty, $iwo:literal, $uwo:literal
    ) => {
        #[doc = concat!(
            "Divides `", stringify!($U0), "<B0, S0>` by `", stringify!($U1), "<B1, S1>`.\n\nRequires `B0 <= ",
            $uw0, "`, `B1 <= ", $uw1, "`, `S0` & `S1` in `-1024..=1087`, and `S0 - S1` in `-256..=255`."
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
            $iw0, "`, `B1 <= ", $uw1, "`, `S0` & `S1` in `-1024..=1087`, and `S0 - S1` in `-256..=255`."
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
            "Divides `", stringify!($U0), "<B0, S0>` by `", stringify!($I1), "<B1, S1, F1>`.\n\nRequires `B0 <= ",
            $uw0, "`, `B1 <= ", $iw1, "`, `B0 + 1 <= ",
            $iwo, "`, `S0` & `S1` in `-1024..=1087`, and `S0 - S1` in `-256..=255`."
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
            "Divides `", stringify!($I0), "<B0, S0, F0>` by `", stringify!($I1), "<B1, S1, F1>`.\n\nRequires `B0 <= ",
            $iw0, "`, `B1 <= ", $iw1, "`, `B0 + F0 <= ",
            $iwo, "`, `S0` & `S1` in `-1024..=1087`, and `S0 - S1` in `-256..=255`."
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

for_op_pairs!(div_impl);
