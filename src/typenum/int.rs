use super::*;

// Lossless integer <-> fixed-point `From` conversions guarded by exact typenum bounds.

macro_rules! fp_to_int_req {
    (@int_wider; $T:ident, $max:expr) => {
        concat!("Requires `B <= ", doc_w!($T), "`, `S <= 0`, and `B - S <= ", $max, "`.")
    };
    (@$other:ident; $T:ident, $max:expr) => {
        concat!("Requires `S <= 0` and `B - S <= ", $max, "`.")
    };
}

macro_rules! int_to_fp_req {
    (@same_width, u; $U0:ident, $U:ident) => {
        concat!("Requires `B == ", doc_w!($U), "` and `S == 0`.")
    };
    (@fp_wider, u; $U0:ident, $U:ident) => {
        concat!("Requires `S >= 0` and `", doc_w!($U0), " + S <= B <= ", doc_w!($U), "`.")
    };
    (@same_width, i; $I0:ident, $I:ident) => {
        concat!("Requires `B == ", doc_w!($I), "`, `S == 0`, and `F = true`.")
    };
    (@fp_wider, i; $I0:ident, $I:ident) => {
        concat!("Requires `S >= 0` and `", doc_w!($I0), " + S + !F <= B <= ", doc_w!($I), "`.")
    };
}

macro_rules! from_int_pair {
    (@fp_to_int @$rel:ident; $i:ty, $u:ty, $I0:ident, $U0:ident, $Wi:tt, $I:ident, $U:ident, $Wf:tt) => {
        #[doc = concat!(
            "Converts `", stringify!($U), "<B, S>` to `", stringify!($u), "`.\n\n",
            fp_to_int_req!(@$rel; $U, doc_w!($U0))
        )]
        impl<const B: u32, const S: i32> From<$U<B, S>> for $u
        where
            Bits<B>: ToInt,
            Shift<S>: ToInt,
            U<B>: Le<$Wf> + TSub<I<S>>,
            I<S>: Le<Z0>,
            Diff<U<B>, I<S>>: Le<$Wi>,
        {
            fn from(val: $U<B, S>) -> Self {
                val.into_fp()
            }
        }

        #[doc = concat!(
            "Converts `", stringify!($U), "<B, S>` to `", stringify!($i), "`.\n\n",
            fp_to_int_req!(@$rel; $U, doc_wm1!($I0))
        )]
        impl<const B: u32, const S: i32> From<$U<B, S>> for $i
        where
            Bits<B>: ToInt,
            Shift<S>: ToInt,
            U<B>: Le<$Wf> + TSub<I<S>>,
            I<S>: Le<Z0>,
            Diff<U<B>, I<S>>: Inc,
            Inc1<Diff<U<B>, I<S>>>: Le<$Wi>,
        {
            fn from(val: $U<B, S>) -> Self {
                val.into_fp()
            }
        }

        #[doc = concat!(
            "Converts `", stringify!($I), "<B, S, F>` to `", stringify!($i), "`.\n\n",
            fp_to_int_req!(@$rel; $I, doc_w!($I0))
        )]
        impl<const B: u32, const S: i32, const F: bool> From<$I<B, S, F>> for $i
        where
            Bits<B>: ToInt,
            Shift<S>: ToInt,
            U<B>: Le<$Wf> + TSub<I<S>>,
            I<S>: Le<Z0>,
            Diff<U<B>, I<S>>: Le<$Wi>,
        {
            fn from(val: $I<B, S, F>) -> Self {
                val.into_fp()
            }
        }
    };

    (@int_to_fp_le @$rel:ident; $i:ty, $u:ty, $I0:ident, $U0:ident, $Wi:tt, $I:ident, $U:ident, $Wf:tt) => {
        #[doc = concat!(
            "Converts `", stringify!($u), "` to `", stringify!($U), "<B, S>`.\n\n",
            int_to_fp_req!(@$rel, u; $U0, $U)
        )]
        impl<const B: u32, const S: i32> From<$u> for $U<B, S>
        where
            Bits<B>: ToInt,
            Shift<S>: ToInt,
            Z0: Le<I<S>>,
            $Wi: TAdd<I<S>>,
            Sum<$Wi, I<S>>: Le<U<B>>,
            U<B>: Le<$Wf>,
        {
            fn from(val: $u) -> Self {
                val.into_fp()
            }
        }

        #[doc = concat!(
            "Converts `", stringify!($i), "` to `", stringify!($I), "<B, S, F>`.\n\n",
            int_to_fp_req!(@$rel, i; $I0, $I)
        )]
        impl<const B: u32, const S: i32, const F: bool> From<$i> for $I<B, S, F>
        where
            Bits<B>: ToInt,
            Shift<S>: ToInt,
            Bool<F>: ToBool,
            Z0: Le<I<S>>,
            $Wi: TAdd<I<S>>,
            Sum<$Wi, I<S>>: Inc,
            <TB<F> as TBool>::IncUnless<Sum<$Wi, I<S>>>: Le<U<B>>,
            U<B>: Le<$Wf>,
        {
            fn from(val: $i) -> Self {
                val.into_fp()
            }
        }
    };

    (@int_to_fp_lt $u:ty, $U0:ident, $Wi:tt, $I:ident, $Wf:tt) => {
        #[doc = concat!(
            "Converts `", stringify!($u), "` to `", stringify!($I), "<B, S, F>`.\n\n",
            "Requires `S >= 0` and `", doc_wp1!($U0), " + S <= B <= ", doc_w!($I), "`."
        )]
        impl<const B: u32, const S: i32, const F: bool> From<$u> for $I<B, S, F>
        where
            Bits<B>: ToInt,
            Shift<S>: ToInt,
            Z0: Le<I<S>>,
            $Wi: TAdd<I<S>>,
            Sum<$Wi, I<S>>: Inc,
            Inc1<Sum<$Wi, I<S>>>: Le<U<B>>,
            U<B>: Le<$Wf>,
        {
            fn from(val: $u) -> Self {
                val.into_fp()
            }
        }
    };

    (@int_wider ($i:ty, $u:ty, $I0:ident, $U0:ident, $Wi:tt, $I:ident, $U:ident, $Wf:tt)) => {
        from_int_pair!(@fp_to_int @int_wider; $i, $u, $I0, $U0, $Wi, $I, $U, $Wf);
    };

    (@same_width ($i:ty, $u:ty, $I0:ident, $U0:ident, $W:tt, $I:ident, $U:ident, $Wf:tt)) => {
        from_int_pair!(@fp_to_int @same_width; $i, $u, $I0, $U0, $W, $I, $U, $W);
        from_int_pair!(@int_to_fp_le @same_width; $i, $u, $I0, $U0, $W, $I, $U, $W);
    };

    (@fp_wider ($i:ty, $u:ty, $I0:ident, $U0:ident, $Wi:tt, $I:ident, $U:ident, $Wf:tt)) => {
        from_int_pair!(@fp_to_int @fp_wider; $i, $u, $I0, $U0, $Wi, $I, $U, $Wf);
        from_int_pair!(@int_to_fp_le @fp_wider; $i, $u, $I0, $U0, $Wi, $I, $U, $Wf);
        from_int_pair!(@int_to_fp_lt $u, $U0, $Wi, $I, $Wf);
    };
}

macro_rules! for_int_fp_pairs {
    ($cb:ident) => {
        #[cfg(target_pointer_width = "16")]
        for_int_fp_pairs!(@with_psize $cb, P16);
        #[cfg(target_pointer_width = "32")]
        for_int_fp_pairs!(@with_psize $cb, P32);
        #[cfg(target_pointer_width = "64")]
        for_int_fp_pairs!(@with_psize $cb, P64);
    };
    (@with_psize $cb:ident, $Psize:tt) => {
        for_int_fp_pairs!(
            @matrix $cb;
            (i8, u8, I8, U8, P8),
            (i16, u16, I16, U16, P16),
            (i32, u32, I32, U32, P32),
            (i64, u64, I64, U64, P64),
            (i128, u128, I128, U128, P128),
            (isize, usize, Isize, Usize, $Psize),
        );
    };
    (@matrix $cb:ident; $($p:tt),* $(,)?) => {
        for_int_fp_pairs!(@outer $cb; [$($p),*], [$($p),*]);
    };
    (@outer $cb:ident; [$($lhs:tt),*], $fps:tt) => {
        $( for_int_fp_pairs!(@inner $cb; $lhs, $fps); )*
    };
    (@inner $cb:ident; $lhs:tt, [$($rhs:tt),*]) => {
        $( for_int_fp_pairs!(@dispatch $cb; $lhs, $rhs); )*
    };
    (@dispatch $cb:ident; ($i:ty, $u:ty, $I0:ident, $U0:ident, $Wi:tt), ($i1:ty, $u1:ty, $I:ident, $U:ident, $Wf:tt)) => {
        for_int_fp_pairs!(@cmp $cb; $Wi, $Wf; ($i, $u, $I0, $U0, $Wi, $I, $U, $Wf));
    };
    (@cmp $cb:ident; P8, P8; $args:tt)     => { $cb!(@same_width $args); };
    (@cmp $cb:ident; P16, P16; $args:tt)   => { $cb!(@same_width $args); };
    (@cmp $cb:ident; P32, P32; $args:tt)   => { $cb!(@same_width $args); };
    (@cmp $cb:ident; P64, P64; $args:tt)   => { $cb!(@same_width $args); };
    (@cmp $cb:ident; P128, P128; $args:tt) => { $cb!(@same_width $args); };
    (@cmp $cb:ident; P8, $Wf:tt; $args:tt)   => { $cb!(@fp_wider $args); };
    (@cmp $cb:ident; $Wi:tt, P8; $args:tt)   => { $cb!(@int_wider $args); };
    (@cmp $cb:ident; P16, $Wf:tt; $args:tt)  => { $cb!(@fp_wider $args); };
    (@cmp $cb:ident; $Wi:tt, P16; $args:tt)  => { $cb!(@int_wider $args); };
    (@cmp $cb:ident; P32, $Wf:tt; $args:tt)  => { $cb!(@fp_wider $args); };
    (@cmp $cb:ident; $Wi:tt, P32; $args:tt)  => { $cb!(@int_wider $args); };
    (@cmp $cb:ident; P64, P128; $args:tt)    => { $cb!(@fp_wider $args); };
    (@cmp $cb:ident; P128, P64; $args:tt)    => { $cb!(@int_wider $args); };
}

for_int_fp_pairs!(from_int_pair);
