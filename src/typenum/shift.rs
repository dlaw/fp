use core::ops::{Shl, Shr};

use super::*;

macro_rules! shift_impl {
    ($($I:ident: $i:ty, $U:ident: $u:ty, $MaxT:tt);* $(;)?) => {
        $(
            #[doc = concat!(
                "Shifts `", stringify!($U), "<B, S>` left by `N` bits (multiplying by `2^N`).\n\n",
                "Requires `B <= ", doc_w!($U), "`, `S` & `N` in `-1024..=1087`, and `S - N` in `-256..=255`."
            )]
            impl<const B: u32, const S: i32, const N: i32> Shl<Shift<N>> for $U<B, S>
            where
                Bits<B>: ToInt,
                U<B>: Le<$MaxT>,
                Shift<S>: ToInt,
                Shift<N>: ToInt,
                I<S>: TSub<I<N>>,
                Diff<I<S>, I<N>>: FromShift,
            {
                #[doc = concat!("`Output = ", stringify!($U), "<B, S - N>`")]
                type Output = <Diff<I<S>, I<N>> as FromShift>::Fp<$u, B, true>;
                fn shl(self, _rhs: Shift<N>) -> Self::Output {
                    Num::shl::<N, _>(self)
                }
            }

            #[doc = concat!(
                "Shifts `", stringify!($I), "<B, S, F>` left by `N` bits (multiplying by `2^N`).\n\n",
                "Requires `B <= ", doc_w!($I), "`, `S` & `N` in `-1024..=1087`, and `S - N` in `-256..=255`."
            )]
            impl<const B: u32, const S: i32, const F: bool, const N: i32> Shl<Shift<N>>
                for $I<B, S, F>
            where
                Bits<B>: ToInt,
                U<B>: Le<$MaxT>,
                Shift<S>: ToInt,
                Shift<N>: ToInt,
                I<S>: TSub<I<N>>,
                Diff<I<S>, I<N>>: FromShift,
            {
                #[doc = concat!("`Output = ", stringify!($I), "<B, S - N, F>`")]
                type Output = <Diff<I<S>, I<N>> as FromShift>::Fp<$i, B, F>;
                fn shl(self, _rhs: Shift<N>) -> Self::Output {
                    Num::shl::<N, _>(self)
                }
            }

            #[doc = concat!(
                "Shifts `", stringify!($U), "<B, S>` right by `N` bits (dividing by `2^N`).\n\n",
                "Requires `B <= ", doc_w!($U), "`, `S` & `N` in `-1024..=1087`, and `S + N` in `-256..=255`."
            )]
            impl<const B: u32, const S: i32, const N: i32> Shr<Shift<N>> for $U<B, S>
            where
                Bits<B>: ToInt,
                U<B>: Le<$MaxT>,
                Shift<S>: ToInt,
                Shift<N>: ToInt,
                I<S>: TAdd<I<N>>,
                Sum<I<S>, I<N>>: FromShift,
            {
                #[doc = concat!("`Output = ", stringify!($U), "<B, S + N>`")]
                type Output = <Sum<I<S>, I<N>> as FromShift>::Fp<$u, B, true>;
                fn shr(self, _rhs: Shift<N>) -> Self::Output {
                    Num::shr::<N, _>(self)
                }
            }

            #[doc = concat!(
                "Shifts `", stringify!($I), "<B, S, F>` right by `N` bits (dividing by `2^N`).\n\n",
                "Requires `B <= ", doc_w!($I), "`, `S` & `N` in `-1024..=1087`, and `S + N` in `-256..=255`."
            )]
            impl<const B: u32, const S: i32, const F: bool, const N: i32> Shr<Shift<N>>
                for $I<B, S, F>
            where
                Bits<B>: ToInt,
                U<B>: Le<$MaxT>,
                Shift<S>: ToInt,
                Shift<N>: ToInt,
                I<S>: TAdd<I<N>>,
                Sum<I<S>, I<N>>: FromShift,
            {
                #[doc = concat!("`Output = ", stringify!($I), "<B, S + N, F>`")]
                type Output = <Sum<I<S>, I<N>> as FromShift>::Fp<$i, B, F>;
                fn shr(self, _rhs: Shift<N>) -> Self::Output {
                    Num::shr::<N, _>(self)
                }
            }
        )*
    };
}

for_single_types!(shift_impl);
