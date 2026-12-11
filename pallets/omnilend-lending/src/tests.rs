
use crate::{mock::*, Error, Event, Supplied};
use frame::testing_prelude::*;
use frame::deps::frame_support::{assert_noop, assert_ok};
#[test]
fn alice_can_supply_successfully() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);

        let alice = 1;

        assert_ok!(OmniLend::supply(
            RuntimeOrigin::signed(alice),
            1_000
        ));

        assert_eq!(Supplied::<Test>::get(alice), 1_000);

        System::assert_last_event(
            Event::SuppliedSuccessfully {
                who: alice,
                amount: 1_000,
            }
            .into(),
        );
    });
}

#[test]
fn multiple_supplies_accumulate() {
    new_test_ext().execute_with(|| {
        let alice = 1;

        assert_ok!(OmniLend::supply(
            RuntimeOrigin::signed(alice),
            1_000
        ));

        assert_ok!(OmniLend::supply(
            RuntimeOrigin::signed(alice),
            500
        ));

        assert_eq!(Supplied::<Test>::get(alice), 1_500);
    });
}

#[test]
fn zero_supply_is_rejected() {
    new_test_ext().execute_with(|| {
        let alice = 1;

        assert_noop!(
            OmniLend::supply(RuntimeOrigin::signed(alice), 0),
            Error::<Test>::ZeroAmount
        );

        assert_eq!(Supplied::<Test>::get(alice), 0);
    });
}

#[test]
fn supply_overflow_is_rejected() {
    new_test_ext().execute_with(|| {
        let alice = 1;

        Supplied::<Test>::insert(alice, u128::MAX);

        assert_noop!(
            OmniLend::supply(RuntimeOrigin::signed(alice), 1),
            Error::<Test>::BalanceOverflow
        );

        assert_eq!(Supplied::<Test>::get(alice), u128::MAX);
    });
}
