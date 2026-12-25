use core::ops::Mul;

use super::*;

macro_rules! mul_impl {
    (
        $I0:ident: $i0:ty, $U0:ident: $u0:ty, $Max0:ty, $iw0:literal, $uw0:literal;
        $I1:ident: $i1:ty, $U1:ident: $u1:ty, $Max1:ty, $iw1:literal, $uw1:literal =>
        $Io:ident: $io:ty, $Uo:ident: $uo:ty, $MaxOut:ty, $iwo:literal, $uwo:literal
    ) => {
        #[doc = concat!(
            "Multiplies `", stringify!($U0), "<B0, S0>` by `", stringify!($U1), "<B1, S1>`.\n\nRequires `B0 <= ",
            $uw0, "`, `B1 <= ", $uw1, "`, `B0 + B1 <= ",
            $uwo, "`, `S0` & `S1` in `-1024..=1087`, and `S0 + S1` in `-256..=255`."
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
            "Multiplies `", stringify!($I0), "<B0, S0, F0>` by `", stringify!($U1), "<B1, S1>`.\n\nRequires `B0 <= ",
            $iw0, "`, `B1 <= ", $uw1, "`, `B0 + B1 <= ",
            $iwo, "`, `S0` & `S1` in `-1024..=1087`, and `S0 + S1` in `-256..=255`."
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
            "Multiplies `", stringify!($U0), "<B0, S0>` by `", stringify!($I1), "<B1, S1, F1>`.\n\nRequires `B0 <= ",
            $uw0, "`, `B1 <= ", $iw1, "`, `B0 + B1 <= ",
            $iwo, "`, `S0` & `S1` in `-1024..=1087`, and `S0 + S1` in `-256..=255`."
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
            $iw0, "`, `B1 <= ", $iw1, "`, `B0 + B1 - !(F0 && F1) <= ",
            $iwo, "`, `S0` & `S1` in `-1024..=1087`, and `S0 + S1` in `-256..=255`."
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

for_op_pairs!(mul_impl);
