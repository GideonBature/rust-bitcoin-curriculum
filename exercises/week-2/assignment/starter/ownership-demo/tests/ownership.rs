use ownership_demo::{demo_copy, demo_immutable_borrow, demo_move, demo_mutable_borrow};

#[test]
fn move_transfers_ownership() {
    let result = demo_move();
    assert!(result.contains("block"));
}

#[test]
fn immutable_borrow_allows_two_readers() {
    let (a, b) = demo_immutable_borrow();
    assert_eq!(a, b);
    assert_eq!(a, "coinbase");
}

#[test]
fn mutable_borrow_updates_value() {
    assert_eq!(demo_mutable_borrow(), 1);
}

#[test]
fn copy_types_remain_valid() {
    let (x, y) = demo_copy();
    assert_eq!(x, 100);
    assert_eq!(y, 100);
}
