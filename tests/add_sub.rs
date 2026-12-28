use fp::Num;

fn validate<A: Num, B: Num, C: Num>()
where
    B::Raw: TryFrom<A::Raw>,
    C::Raw: TryFrom<A::Raw>,
{
    for a0 in [A::MIN, A::ZERO, A::MAX] {
        let a0_b = B::Raw::try_from(a0.raw()).ok().unwrap();
        let a0_c = C::Raw::try_from(a0.raw()).ok().unwrap();
        for a1 in [A::MIN, A::ZERO, A::MAX] {
            let a1_b = B::Raw::try_from(a1.raw()).ok().unwrap();
            let a1_c = C::Raw::try_from(a1.raw()).ok().unwrap();
            assert!(a0.add::<A, B>(a1) >= B::MIN);
            assert!(a0.add::<A, B>(a1) <= B::MAX);
            assert_eq!(a0_b + a1_b, a0.add::<A, B>(a1).raw());
            assert!(a0.sub::<A, C>(a1) >= C::MIN);
            assert!(a0.sub::<A, C>(a1) <= C::MAX);
            assert_eq!(a0_c - a1_c, a0.sub::<A, C>(a1).raw());
        }
        assert!(a0.neg::<C>() >= C::MIN);
        assert!(a0.neg::<C>() <= C::MAX);
        assert_eq!(C::Raw::ZERO - a0_c, a0.neg::<C>().raw());
    }
}

#[test]
fn add_sub_limits() {
    use fp::*;
    validate::<I8<7, -3, true>, I8<8, -3, true>, I8<8, -3, false>>();
    validate::<I8<7, -3, false>, I8<8, -3, false>, I8<8, -3, false>>();
    validate::<I32<4, 0, true>, I32<5, 0, true>, I32<5, 0, false>>();
    validate::<U8<7, -3>, U8<8, -3>, I8<8, -3, false>>();
    validate::<Usize<12, 0>, Usize<13, 0>, Isize<13, 0, false>>();
    validate::<U128<127, 41>, U128<128, 41>, I128<128, 41, false>>();

    // Tighter bounds enabled by FULL = false
    assert_eq!(I8::<8, 0, false>::MIN.neg::<I8<8, 0, false>>(), I8::MAX);
    assert_eq!(I8::<8, 0, false>::MAX.neg::<I8<8, 0, false>>(), I8::MIN);
    assert_eq!(
        I8::<7, 0, false>::MIN.add::<I8<7, 0, true>, I8<8, 0, false>>(I8::MIN),
        I8::MIN
    );
    assert_eq!(
        I8::<7, 0, true>::MIN.add::<I8<6, 0, true>, I8<8, 0, false>>(I8::MIN).raw(),
        -96
    );

    // Mixed raw widths and mixed signedness
    assert_eq!(U8::<8, 0>::MAX.add::<U8<8, 0>, U16<9, 0>>(U8::MAX).raw(), 510);
    assert_eq!(U8::<4, 0>::MAX.add::<U8<4, 0>, I8<6, 0, false>>(U8::MAX).raw(), 30);
    assert_eq!(U8::<8, 0>::MAX.add::<I8<8, 0, true>, I16<10, 0, false>>(I8::MAX).raw(), 382);
    assert_eq!(U8::<8, 0>::ZERO.add::<I8<8, 0, true>, I16<10, 0, false>>(I8::MIN).raw(), -128);
    assert_eq!(U8::<8, 0>::MAX.sub::<I8<8, 0, true>, I16<10, 0, false>>(I8::MIN).raw(), 383);
    assert_eq!(I8::<8, 0, true>::MIN.sub::<U8<8, 0>, I16<10, 0, false>>(U8::MAX).raw(), -383);
    assert_eq!(U8::<8, 0>::MAX.neg::<I16<9, 0, false>>().raw(), -255);
    assert_eq!(I8::<8, 0, true>::MIN.neg::<I16<9, 0, false>>().raw(), 128);
}
