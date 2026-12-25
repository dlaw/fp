use core::ops::{Add, Neg, Sub};

use super::*;

macro_rules! neg_impl {
    ($($I:ident: $i:ty, $U:ident: $u:ty, $MaxT:ty, $iw:literal, $uw:literal);* $(;)?) => {
        $(
            #[doc = concat!(
                "Negates `", stringify!($U), "<B, S>`.\n\nRequires `B + 1 <= ", $iw, "`."
            )]
            impl<const B: u32, const S: i32> Neg for $U<B, S>
            where
                Bits<B>: ToInt,
                U<B>: Inc,
                Inc1<U<B>>: FromBits + Le<$MaxT>,
            {
                #[doc = concat!("`Output = ", stringify!($I), "<B + 1, S, false>`")]
                type Output = <Inc1<U<B>> as FromBits>::FpConstShift<$i, S, false>;
                fn neg(self) -> Self::Output {
                    Num::neg(self)
                }
            }

            #[doc = concat!(
                "Negates `", stringify!($I), "<B, S, F>`.\n\nRequires `B + F <= ", $iw, "`."
            )]
            impl<const B: u32, const S: i32, const F: bool> Neg for $I<B, S, F>
            where
                Bits<B>: ToInt,
                U<B>: Inc,
                Bool<F>: ToBool,
                <TB<F> as TBool>::IncIf<U<B>>: FromBits + Le<$MaxT>,
            {
                #[doc = concat!("`Output = ", stringify!($I), "<B + F, S, false>`")]
                type Output = <<TB<F> as TBool>::IncIf<U<B>> as FromBits>::FpConstShift<$i, S, false>;
                fn neg(self) -> Self::Output {
                    Num::neg(self)
                }
            }
        )*
    };
}

macro_rules! add_sub_impl {
    (
        $I0:ident: $i0:ty, $U0:ident: $u0:ty, $Max0:ty, $iw0:literal, $uw0:literal;
        $I1:ident: $i1:ty, $U1:ident: $u1:ty, $Max1:ty, $iw1:literal, $uw1:literal =>
        $Io:ident: $io:ty, $Uo:ident: $uo:ty, $MaxOut:ty, $iwo:literal, $uwo:literal
    ) => {
        #[doc = concat!(
            "Adds `", stringify!($U0), "<B0, S>` and `", stringify!($U1), "<B1, S>`.\n\nRequires `B0 <= ",
            $uw0, "`, `B1 <= ", $uw1, "`, and `max(B0, B1) + 1 <= ", $uwo, "`."
        )]
        impl<const B0: u32, const B1: u32, const S: i32> Add<$U1<B1, S>> for $U0<B0, S>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0> + Cmp<U<B1>>,
            U<B1>: Le<$Max1>,
            Max<U<B0>, U<B1>>: Inc,
            Inc1<Max<U<B0>, U<B1>>>: FromBits + Le<$MaxOut>,
        {
            #[doc = concat!("`Output = ", stringify!($Uo), "<max(B0, B1) + 1, S>`")]
            type Output = <Inc1<Max<U<B0>, U<B1>>> as FromBits>::FpConstShift<$uo, S, true>;
            fn add(self, rhs: $U1<B1, S>) -> Self::Output {
                Num::add(self, rhs)
            }
        }

        #[doc = concat!(
            "Adds `", stringify!($I0), "<B0, S, F0>` and `", stringify!($I1), "<B1, S, F1>`.\n\nRequires `B0 <= ",
            $iw0, "`, `B1 <= ", $iw1, "`, and `max(B0, B1) + 1 <= ", $iwo, "`."
        )]
        impl<const B0: u32, const B1: u32, const S: i32, const F0: bool, const F1: bool>
            Add<$I1<B1, S, F1>> for $I0<B0, S, F0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0> + Cmp<U<B1>>,
            U<B1>: Le<$Max1>,
            Bool<F0>: ToBool,
            Bool<F1>: ToBool,
            Max<U<B0>, U<B1>>: Inc,
            Inc1<Max<U<B0>, U<B1>>>: FromBits + Le<$MaxOut>,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<max(B0, B1) + 1, S, (B0 == B1) && F0 && F1>`")]
            type Output = <And<IsEq<U<B0>, U<B1>>, And<TB<F0>, TB<F1>>> as TBool>::FpConstShift<
                $io,
                Inc1<Max<U<B0>, U<B1>>>,
                S,
            >;
            fn add(self, rhs: $I1<B1, S, F1>) -> Self::Output {
                Num::add(self, rhs)
            }
        }

        #[doc = concat!(
            "Subtracts `", stringify!($U1), "<B1, S>` from `", stringify!($U0), "<B0, S>`.\n\nRequires `B0 <= ",
            $uw0, "`, `B1 <= ", $uw1, "`, and `max(B0, B1) + 1 <= ", $iwo, "`."
        )]
        impl<const B0: u32, const B1: u32, const S: i32> Sub<$U1<B1, S>> for $U0<B0, S>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0> + Cmp<U<B1>>,
            U<B1>: Le<$Max1>,
            Max<U<B0>, U<B1>>: Inc,
            Inc1<Max<U<B0>, U<B1>>>: FromBits + Le<$MaxOut>,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<max(B0, B1) + 1, S, false>`")]
            type Output = <Inc1<Max<U<B0>, U<B1>>> as FromBits>::FpConstShift<$io, S, false>;
            fn sub(self, rhs: $U1<B1, S>) -> Self::Output {
                Num::sub(self, rhs)
            }
        }

        #[doc = concat!(
            "Subtracts `", stringify!($I1), "<B1, S, F1>` from `", stringify!($I0), "<B0, S, F0>`.\n\nRequires `B0 <= ",
            $iw0, "`, `B1 <= ", $iw1, "`, and `max(B0, B1) + 1 <= ", $iwo, "`."
        )]
        impl<const B0: u32, const B1: u32, const S: i32, const F0: bool, const F1: bool>
            Sub<$I1<B1, S, F1>> for $I0<B0, S, F0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0> + Cmp<U<B1>>,
            U<B1>: Le<$Max1>,
            Max<U<B0>, U<B1>>: Inc,
            Inc1<Max<U<B0>, U<B1>>>: FromBits + Le<$MaxOut>,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<max(B0, B1) + 1, S, false>`")]
            type Output = <Inc1<Max<U<B0>, U<B1>>> as FromBits>::FpConstShift<$io, S, false>;
            fn sub(self, rhs: $I1<B1, S, F1>) -> Self::Output {
                Num::sub(self, rhs)
            }
        }
    };
}

for_single_types!(neg_impl);
for_op_pairs!(add_sub_impl);
