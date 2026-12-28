use fp::*;

#[test]
fn shifts_and_truncate() {
    // Shifts change only the type-level shift (raw value unchanged)
    let x = I8::<4, 2>::new(-5).unwrap();
    assert_eq!(x.shl::<3, I8<4, -1>>().raw(), -5);
    assert_eq!(x.shl::<-3, I8<4, 5>>().raw(), -5);
    assert_eq!(x.shr::<3, I8<4, 5>>().raw(), -5);
    assert_eq!(x.shr::<-3, I8<4, -1>>().raw(), -5);
    assert_eq!(U8::<8, 0>::MAX.shl::<2, I16<9, -2, false>>().raw(), 255);
    assert_eq!(U8::<8, 0>::MAX.shr::<2, U16<8, 2>>().raw(), 255);

    // Truncate right-shifts raw bits and reduces shift to match
    assert_eq!(I8::<4, 4>::new(-1).unwrap().truncate::<4, I8<1, 0, true>>().raw(), -1);
    assert_eq!(I8::<4, 4, false>::MIN.truncate::<1, I8<3, 3, true>>().raw(), -4);
    assert_eq!(I8::<0, 4>::ZERO.truncate::<4, I8<1, 0, true>>(), I8::ZERO);
    assert_eq!(U8::<4, 4>::MAX.truncate::<4, U8<0, 0>>(), U8::ZERO);
    assert_eq!(U16::<12, 4>::MAX.truncate::<4, U8<8, 0>>(), U8::MAX);
    assert_eq!(U16::<11, 4>::MAX.truncate::<4, I8<8, 0, false>>(), I8::MAX);
    assert_eq!(I16::<12, 4, false>::MIN.truncate::<4, I8<8, 0, true>>(), I8::MIN);
}
