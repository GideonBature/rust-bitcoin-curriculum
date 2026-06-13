//! E3.B — Option, Result, custom errors, ? operator

use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum KataError {
    #[error("division by zero")]
    DivisionByZero,
    #[error("overflow")]
    Overflow,
    #[error("missing value")]
    Missing,
}

/// TODO: Return None when divisor is zero.
pub fn safe_div(_a: u64, _b: u64) -> Option<u64> {
    todo!("implement safe_div")
}

/// TODO: Return Err on zero; use ? in a chain of at least 2 operations.
pub fn compute_fee(_base: u64, _divisor: u64) -> Result<u64, KataError> {
    todo!("implement compute_fee")
}

/// TODO: Map Option -> Result using Missing error.
pub fn require_some(_value: Option<u64>) -> Result<u64, KataError> {
    todo!("implement require_some")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_div_works() {
        assert_eq!(safe_div(10, 2), Some(5));
        assert_eq!(safe_div(10, 0), None);
    }

    #[test]
    fn compute_fee_errors() {
        assert_eq!(compute_fee(100, 0), Err(KataError::DivisionByZero));
    }
}
