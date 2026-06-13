//! Week 2 ownership exercises — library API tested by `tests/ownership.rs`.

pub fn take_ownership(s: String) -> String {
    s + "!"
}

pub fn bump(n: &mut u64) {
    *n += 1;
}

pub fn demo_move() -> String {
    let block_id = String::from("block-1");
    todo!("Week 2: move block_id into take_ownership")
}

pub fn demo_immutable_borrow() -> (String, String) {
    let label = String::from("coinbase");
    todo!("Week 2: return two immutable borrows as owned Strings for testing")
}

pub fn demo_mutable_borrow() -> u64 {
    let mut height = 0u64;
    todo!("Week 2: bump height via &mut")
}

pub fn demo_copy() -> (u64, u64) {
    let x = 100u64;
    let y = x;
    (x, y)
}

pub fn intentional_error_documented() -> &'static str {
    "documented in source comments"
}
