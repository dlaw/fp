use core::ops::{Add, Neg, Sub};

use super::*;

macro_rules! neg_impl {
    ($($I:ident: $i:ty, $U:ident: $u:ty, $MaxT:tt);* $(;)?) => {
        $(
            #[doc = concat!(
                "Negates `", stringify!($U), "<B, S>`.\n\nRequires `B < ", doc_w!($I), "`."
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
                "Negates `", stringify!($I), "<B, S, F>`.\n\nRequires `B + F <= ", doc_w!($I), "`."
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

macro_rules! add_sub_req {
    (@same, same_sign; $T0:ident, $T1:ident) => {
        concat!("Requires `B0 < ", doc_w!($T0), "` and `B1 < ", doc_w!($T1), "`.")
    };
    (@lhs_wider, same_sign; $T0:ident, $T1:ident) => {
        concat!("Requires `B0 < ", doc_w!($T0), "` and `B1 <= ", doc_w!($T1), "`.")
    };
    (@rhs_wider, same_sign; $T0:ident, $T1:ident) => {
        concat!("Requires `B0 <= ", doc_w!($T0), "` and `B1 < ", doc_w!($T1), "`.")
    };
    (@same, iu; $T0:ident, $T1:ident) => {
        concat!("Requires `B0 < ", doc_w!($T0), "` and `B1 <= ", doc_wm2!($T1), "`.")
    };
    (@lhs_wider, iu; $T0:ident, $T1:ident) => {
        concat!("Requires `B0 < ", doc_w!($T0), "` and `B1 <= ", doc_w!($T1), "`.")
    };
    (@rhs_wider, iu; $T0:ident, $T1:ident) => {
        concat!("Requires `B0 <= ", doc_w!($T0), "` and `B1 <= ", doc_wm2!($T1), "`.")
    };
    (@same, ui; $T0:ident, $T1:ident) => {
        concat!("Requires `B0 <= ", doc_wm2!($T0), "` and `B1 < ", doc_w!($T1), "`.")
    };
    (@lhs_wider, ui; $T0:ident, $T1:ident) => {
        concat!("Requires `B0 <= ", doc_wm2!($T0), "` and `B1 <= ", doc_w!($T1), "`.")
    };
    (@rhs_wider, ui; $T0:ident, $T1:ident) => {
        concat!("Requires `B0 <= ", doc_w!($T0), "` and `B1 < ", doc_w!($T1), "`.")
    };
}

macro_rules! add_sub_impl {
    (
        @$rel:ident;
        $I0:ident: $i0:ty, $U0:ident: $u0:ty, $Max0:tt;
        $I1:ident: $i1:ty, $U1:ident: $u1:ty, $Max1:tt =>
        $Io:ident: $io:ty, $Uo:ident: $uo:ty, $MaxOut:tt
    ) => {
        #[doc = concat!(
            "Adds `", stringify!($U0), "<B0, S>` and `", stringify!($U1), "<B1, S>`.\n\n",
            add_sub_req!(@$rel, same_sign; $U0, $U1)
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
            "Adds `", stringify!($I0), "<B0, S, F0>` and `", stringify!($U1), "<B1, S>`.\n\n",
            add_sub_req!(@$rel, iu; $I0, $U1)
        )]
        impl<const B0: u32, const B1: u32, const S: i32, const F0: bool> Add<$U1<B1, S>>
            for $I0<B0, S, F0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B1>: Le<$Max1> + Inc,
            U<B0>: Le<$Max0> + Cmp<Inc1<U<B1>>>,
            Max<U<B0>, Inc1<U<B1>>>: Inc,
            Inc1<Max<U<B0>, Inc1<U<B1>>>>: FromBits + Le<$MaxOut>,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<max(B0, B1 + 1) + 1, S, false>`")]
            type Output = <Inc1<Max<U<B0>, Inc1<U<B1>>>> as FromBits>::FpConstShift<$io, S, false>;
            fn add(self, rhs: $U1<B1, S>) -> Self::Output {
                Num::add(self, rhs)
            }
        }

        #[doc = concat!(
            "Adds `", stringify!($U0), "<B0, S>` and `", stringify!($I1), "<B1, S, F1>`.\n\n",
            add_sub_req!(@$rel, ui; $U0, $I1)
        )]
        impl<const B0: u32, const B1: u32, const S: i32, const F1: bool> Add<$I1<B1, S, F1>>
            for $U0<B0, S>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0> + Inc,
            U<B1>: Le<$Max1>,
            Inc1<U<B0>>: Cmp<U<B1>>,
            Max<Inc1<U<B0>>, U<B1>>: Inc,
            Inc1<Max<Inc1<U<B0>>, U<B1>>>: FromBits + Le<$MaxOut>,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<max(B0 + 1, B1) + 1, S, false>`")]
            type Output = <Inc1<Max<Inc1<U<B0>>, U<B1>>> as FromBits>::FpConstShift<$io, S, false>;
            fn add(self, rhs: $I1<B1, S, F1>) -> Self::Output {
                Num::add(self, rhs)
            }
        }

        #[doc = concat!(
            "Adds `", stringify!($I0), "<B0, S, F0>` and `", stringify!($I1), "<B1, S, F1>`.\n\n",
            add_sub_req!(@$rel, same_sign; $I0, $I1)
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
            "Subtracts `", stringify!($U1), "<B1, S>` from `", stringify!($U0), "<B0, S>`.\n\n",
            add_sub_req!(@$rel, same_sign; $U0, $U1)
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
            "Subtracts `", stringify!($U1), "<B1, S>` from `", stringify!($I0), "<B0, S, F0>`.\n\n",
            add_sub_req!(@$rel, iu; $I0, $U1)
        )]
        impl<const B0: u32, const B1: u32, const S: i32, const F0: bool> Sub<$U1<B1, S>>
            for $I0<B0, S, F0>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B1>: Le<$Max1> + Inc,
            U<B0>: Le<$Max0> + Cmp<Inc1<U<B1>>>,
            Max<U<B0>, Inc1<U<B1>>>: Inc,
            Inc1<Max<U<B0>, Inc1<U<B1>>>>: FromBits + Le<$MaxOut>,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<max(B0, B1 + 1) + 1, S, false>`")]
            type Output = <Inc1<Max<U<B0>, Inc1<U<B1>>>> as FromBits>::FpConstShift<$io, S, false>;
            fn sub(self, rhs: $U1<B1, S>) -> Self::Output {
                Num::sub(self, rhs)
            }
        }

        #[doc = concat!(
            "Subtracts `", stringify!($I1), "<B1, S, F1>` from `", stringify!($U0), "<B0, S>`.\n\n",
            add_sub_req!(@$rel, ui; $U0, $I1)
        )]
        impl<const B0: u32, const B1: u32, const S: i32, const F1: bool> Sub<$I1<B1, S, F1>>
            for $U0<B0, S>
        where
            Bits<B0>: ToInt,
            Bits<B1>: ToInt,
            U<B0>: Le<$Max0> + Inc,
            U<B1>: Le<$Max1>,
            Inc1<U<B0>>: Cmp<U<B1>>,
            Max<Inc1<U<B0>>, U<B1>>: Inc,
            Inc1<Max<Inc1<U<B0>>, U<B1>>>: FromBits + Le<$MaxOut>,
        {
            #[doc = concat!("`Output = ", stringify!($Io), "<max(B0 + 1, B1) + 1, S, false>`")]
            type Output = <Inc1<Max<Inc1<U<B0>>, U<B1>>> as FromBits>::FpConstShift<$io, S, false>;
            fn sub(self, rhs: $I1<B1, S, F1>) -> Self::Output {
                Num::sub(self, rhs)
            }
        }

        #[doc = concat!(
            "Subtracts `", stringify!($I1), "<B1, S, F1>` from `", stringify!($I0), "<B0, S, F0>`.\n\n",
            add_sub_req!(@$rel, same_sign; $I0, $I1)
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

macro_rules! sym_add_sub_int {
    (
        $Trait:ident::$method:ident,
        fp = $FpTy:ty, fp_doc = $fp_doc:expr,
        int = $IntTy:ty,
        params = [$($g:tt)*],
        req = $req:expr,
        out_doc = $out_doc:expr,
        out = $Out:ty,
        where [$($w:tt)*]
    ) => {
        #[doc = concat!(sym_add_sub_int!(@verb $Trait, $fp_doc, stringify!($IntTy)), "\n\n", $req)]
        impl<$($g)*> $Trait<$IntTy> for $FpTy where $($w)* {
            #[doc = $out_doc]
            type Output = $Out;
            fn $method(self, rhs: $IntTy) -> Self::Output {
                Num::$method(self, rhs)
            }
        }

        #[doc = concat!(sym_add_sub_int!(@verb $Trait, stringify!($IntTy), $fp_doc), "\n\n", $req)]
        impl<$($g)*> $Trait<$FpTy> for $IntTy where $($w)* {
            #[doc = $out_doc]
            type Output = $Out;
            fn $method(self, rhs: $FpTy) -> Self::Output {
                Num::$method(self, rhs)
            }
        }
    };
    (@verb Add, $lhs:expr, $rhs:expr) => { concat!("Adds `", $lhs, "` and `", $rhs, "`.") };
    (@verb Sub, $lhs:expr, $rhs:expr) => { concat!("Subtracts `", $rhs, "` from `", $lhs, "`.") };
}

macro_rules! add_sub_int_impl {
    (
        $I0:ident: $i0:ty, $U0:ident: $u0:ty, $Max0:tt;
        $I1:ident: $i1:ty, $U1:ident: $u1:ty, $Max1:tt
    ) => {
        sym_add_sub_int!(
            Add::add,
            fp = $U0<B, 0>, fp_doc = concat!(stringify!($U0), "<B, 0>"),
            int = $u1,
            params = [const B: u32],
            req = concat!("Requires `B < ", doc_w!($U0), "`."),
            out_doc = concat!("`Output = ", stringify!($U0), "<max(B, ", doc_w!($U1), ") + 1, 0>`"),
            out = <Inc1<Max<U<B>, $Max1>> as FromBits>::FpConstShift<$u0, 0, true>,
            where [
                Bits<B>: ToInt,
                U<B>: Cmp<$Max1>,
                Max<U<B>, $Max1>: Inc,
                Inc1<Max<U<B>, $Max1>>: FromBits + Le<$Max0>,
            ]
        );

        sym_add_sub_int!(
            Add::add,
            fp = $I0<B, 0, F>, fp_doc = concat!(stringify!($I0), "<B, 0, F>"),
            int = $u1,
            params = [const B: u32, const F: bool],
            req = concat!("Requires `B < ", doc_w!($I0), "`."),
            out_doc = concat!("`Output = ", stringify!($I0), "<max(B, ", doc_wp1!($U1), ") + 1, 0, false>`"),
            out = <Inc1<Max<U<B>, inc_p!($Max1)>> as FromBits>::FpConstShift<$i0, 0, false>,
            where [
                Bits<B>: ToInt,
                U<B>: Cmp<inc_p!($Max1)>,
                Max<U<B>, inc_p!($Max1)>: Inc,
                Inc1<Max<U<B>, inc_p!($Max1)>>: FromBits + Le<$Max0>,
            ]
        );

        sym_add_sub_int!(
            Add::add,
            fp = $U0<B, 0>, fp_doc = concat!(stringify!($U0), "<B, 0>"),
            int = $i1,
            params = [const B: u32],
            req = concat!("Requires `B <= ", doc_wm2!($I0), "`."),
            out_doc = concat!("`Output = ", stringify!($I0), "<max(B + 1, ", doc_w!($I1), ") + 1, 0, false>`"),
            out = <Inc1<Max<Inc1<U<B>>, $Max1>> as FromBits>::FpConstShift<$i0, 0, false>,
            where [
                Bits<B>: ToInt,
                U<B>: Inc,
                Inc1<U<B>>: Cmp<$Max1>,
                Max<Inc1<U<B>>, $Max1>: Inc,
                Inc1<Max<Inc1<U<B>>, $Max1>>: FromBits + Le<$Max0>,
            ]
        );

        sym_add_sub_int!(
            Add::add,
            fp = $I0<B, 0, F>, fp_doc = concat!(stringify!($I0), "<B, 0, F>"),
            int = $i1,
            params = [const B: u32, const F: bool],
            req = concat!("Requires `B < ", doc_w!($I0), "`."),
            out_doc = concat!("`Output = ", stringify!($I0), "<max(B, ", doc_w!($I1), ") + 1, 0, (B == ", doc_w!($I1), ") && F>`"),
            out = <And<IsEq<U<B>, $Max1>, TB<F>> as TBool>::FpConstShift<$i0, Inc1<Max<U<B>, $Max1>>, 0>,
            where [
                Bits<B>: ToInt,
                Bool<F>: ToBool,
                U<B>: Cmp<$Max1>,
                Max<U<B>, $Max1>: Inc,
                Inc1<Max<U<B>, $Max1>>: FromBits + Le<$Max0>,
            ]
        );

        sym_add_sub_int!(
            Sub::sub,
            fp = $U0<B, 0>, fp_doc = concat!(stringify!($U0), "<B, 0>"),
            int = $u1,
            params = [const B: u32],
            req = concat!("Requires `B < ", doc_w!($I0), "`."),
            out_doc = concat!("`Output = ", stringify!($I0), "<max(B, ", doc_w!($U1), ") + 1, 0, false>`"),
            out = <Inc1<Max<U<B>, $Max1>> as FromBits>::FpConstShift<$i0, 0, false>,
            where [
                Bits<B>: ToInt,
                U<B>: Cmp<$Max1>,
                Max<U<B>, $Max1>: Inc,
                Inc1<Max<U<B>, $Max1>>: FromBits + Le<$Max0>,
            ]
        );

        sym_add_sub_int!(
            Sub::sub,
            fp = $I0<B, 0, F>, fp_doc = concat!(stringify!($I0), "<B, 0, F>"),
            int = $u1,
            params = [const B: u32, const F: bool],
            req = concat!("Requires `B < ", doc_w!($I0), "`."),
            out_doc = concat!("`Output = ", stringify!($I0), "<max(B, ", doc_wp1!($U1), ") + 1, 0, false>`"),
            out = <Inc1<Max<U<B>, inc_p!($Max1)>> as FromBits>::FpConstShift<$i0, 0, false>,
            where [
                Bits<B>: ToInt,
                U<B>: Cmp<inc_p!($Max1)>,
                Max<U<B>, inc_p!($Max1)>: Inc,
                Inc1<Max<U<B>, inc_p!($Max1)>>: FromBits + Le<$Max0>,
            ]
        );

        sym_add_sub_int!(
            Sub::sub,
            fp = $U0<B, 0>, fp_doc = concat!(stringify!($U0), "<B, 0>"),
            int = $i1,
            params = [const B: u32],
            req = concat!("Requires `B <= ", doc_wm2!($I0), "`."),
            out_doc = concat!("`Output = ", stringify!($I0), "<max(B + 1, ", doc_w!($I1), ") + 1, 0, false>`"),
            out = <Inc1<Max<Inc1<U<B>>, $Max1>> as FromBits>::FpConstShift<$i0, 0, false>,
            where [
                Bits<B>: ToInt,
                U<B>: Inc,
                Inc1<U<B>>: Cmp<$Max1>,
                Max<Inc1<U<B>>, $Max1>: Inc,
                Inc1<Max<Inc1<U<B>>, $Max1>>: FromBits + Le<$Max0>,
            ]
        );

        sym_add_sub_int!(
            Sub::sub,
            fp = $I0<B, 0, F>, fp_doc = concat!(stringify!($I0), "<B, 0, F>"),
            int = $i1,
            params = [const B: u32, const F: bool],
            req = concat!("Requires `B < ", doc_w!($I0), "`."),
            out_doc = concat!("`Output = ", stringify!($I0), "<max(B, ", doc_w!($I1), ") + 1, 0, false>`"),
            out = <Inc1<Max<U<B>, $Max1>> as FromBits>::FpConstShift<$i0, 0, false>,
            where [
                Bits<B>: ToInt,
                U<B>: Cmp<$Max1>,
                Max<U<B>, $Max1>: Inc,
                Inc1<Max<U<B>, $Max1>>: FromBits + Le<$Max0>,
            ]
        );
    };
}

for_single_types!(neg_impl);
for_op_pairs!(add_sub_impl);
for_wider_fp_int_pairs!(add_sub_int_impl);
