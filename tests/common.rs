// Compile-time trait-bound probe using Rust's autoref/deref method resolution
// (the "autoref specialization" trick).
//
// `probe!(A, B, <where-bounds>)` evaluates to `true` if `<where-bounds>` holds
// for the concrete types `A` and `B`, and `false` otherwise. This lets tests
// verify both accepted and rejected trait bounds directly in ordinary `#[test]`
// functions instead of slower compile-fail tests.
//
// How it works:
// 1. A local marker type `P<A, B>` and two local traits `Yes` and `No` (both
//    defining `fn ok(&self) -> bool`) are created inside a block so each macro
//    invocation is completely isolated.
// 2. `Yes` is implemented for `&P<A, B>` *only* when `<where-bounds>` holds,
//    while `No` is implemented unconditionally for `P<A, B>`.
// 3. Calling `.ok()` on `&&P<A, B>` causes Rust's method lookup to walk the
//    deref chain (`&&P` -> `&P` -> `P`), checking `&self` trait impls at each
//    step:
//    - At `&&P<A, B>`: neither trait is implemented.
//    - At `&P<A, B>`: `Yes::ok` matches iff `<where-bounds>` is satisfied,
//      stopping resolution and returning `true`.
//    - At `P<A, B>`: if `Yes` did not match, resolution falls back to `No::ok`
//      and returns `false`.
#[allow(unused_macros)]
macro_rules! probe {
    ($A:ty, $B:ty, $($bound:tt)+) => {{
        #[allow(dead_code)]
        trait Yes { fn ok(&self) -> bool { true } }
        #[allow(dead_code)]
        trait No { fn ok(&self) -> bool { false } }
        struct P<A, B>(core::marker::PhantomData<(A, B)>);
        impl<A, B> Yes for &P<A, B> where $($bound)+ {}
        impl<A, B> No for P<A, B> {}
        (&&P::<$A, $B>(core::marker::PhantomData)).ok()
    }};
}

#[allow(unused_imports)]
pub(crate) use probe;
