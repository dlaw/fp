use super::*;

// Lossless integer <-> fixed-point `From` conversions guarded by exact typenum bounds.

macro_rules! from_int_pair {
    (@fp_to_int $i:ty, $u:ty, $Wi:ty, $iw:literal, $uw:literal, $iwm1:literal, $I:ident, $U:ident, $Wf:ty, $ifw:literal, $ufw:literal) => {
        #[doc = concat!(
            "Converts `", stringify!($U), "<B, S>` to `", stringify!($u), "`.\n\n",
            "Requires `B <= ", $ufw, "`, `S <= 0`, and `B - S <= ", $uw, "`."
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
            "Requires `B <= ", $ufw, "`, `S <= 0`, and `B - S <= ", $iwm1, "`."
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
            "Requires `B <= ", $ifw, "`, `S <= 0`, and `B - S <= ", $iw, "`."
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

    (@int_to_fp_le $i:ty, $u:ty, $Wi:ty, $iw:literal, $uw:literal, $I:ident, $U:ident, $Wf:ty, $ifw:literal, $ufw:literal) => {
        #[doc = concat!(
            "Converts `", stringify!($u), "` to `", stringify!($U), "<B, S>`.\n\n",
            "Requires `S >= 0` and `", $uw, " + S <= B <= ", $ufw, "`."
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
            "Requires `S >= 0` and `", $iw, " + S + !F <= B <= ", $ifw, "`."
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

    (@int_to_fp_lt $u:ty, $Wi:ty, $uwp1:literal, $I:ident, $Wf:ty, $ifw:literal) => {
        #[doc = concat!(
            "Converts `", stringify!($u), "` to `", stringify!($I), "<B, S, F>`.\n\n",
            "Requires `S >= 0` and `", $uwp1, " + S <= B <= ", $ifw, "`."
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

    (@int_wider ($i:ty, $u:ty, $Wi:ty, $iw:literal, $uw:literal, $iwm1:literal, $uwp1:literal, $I:ident, $U:ident, $Wf:ty, $ifw:literal, $ufw:literal)) => {
        from_int_pair!(@fp_to_int $i, $u, $Wi, $iw, $uw, $iwm1, $I, $U, $Wf, $ifw, $ufw);
    };

    (@same_width ($i:ty, $u:ty, $W:ty, $iw:literal, $uw:literal, $iwm1:literal, $uwp1:literal, $I:ident, $U:ident, $Wf:ty, $ifw:literal, $ufw:literal)) => {
        from_int_pair!(@fp_to_int $i, $u, $W, $iw, $uw, $iwm1, $I, $U, $W, $ifw, $ufw);
        from_int_pair!(@int_to_fp_le $i, $u, $W, $iw, $uw, $I, $U, $W, $ifw, $ufw);
    };

    (@fp_wider ($i:ty, $u:ty, $Wi:ty, $iw:literal, $uw:literal, $iwm1:literal, $uwp1:literal, $I:ident, $U:ident, $Wf:ty, $ifw:literal, $ufw:literal)) => {
        from_int_pair!(@fp_to_int $i, $u, $Wi, $iw, $uw, $iwm1, $I, $U, $Wf, $ifw, $ufw);
        from_int_pair!(@int_to_fp_le $i, $u, $Wi, $iw, $uw, $I, $U, $Wf, $ifw, $ufw);
        from_int_pair!(@int_to_fp_lt $u, $Wi, $uwp1, $I, $Wf, $ifw);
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
            (i8, u8, I8, U8, P8, "8", "8", "7", "9"),
            (i16, u16, I16, U16, P16, "16", "16", "15", "17"),
            (i32, u32, I32, U32, P32, "32", "32", "31", "33"),
            (i64, u64, I64, U64, P64, "64", "64", "63", "65"),
            (i128, u128, I128, U128, P128, "128", "128", "127", "129"),
            (isize, usize, Isize, Usize, $Psize, "isize::BITS", "usize::BITS", "isize::BITS - 1", "usize::BITS + 1"),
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
    (@dispatch $cb:ident; ($i:ty, $u:ty, $I0:ident, $U0:ident, $Wi:tt, $($iw:literal),*), ($i1:ty, $u1:ty, $I:ident, $U:ident, $Wf:tt, $ifw:literal, $ufw:literal, $ifwm1:literal, $ufwp1:literal)) => {
        for_int_fp_pairs!(@cmp $cb; $Wi, $Wf; ($i, $u, $Wi, $($iw),*, $I, $U, $Wf, $ifw, $ufw));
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
