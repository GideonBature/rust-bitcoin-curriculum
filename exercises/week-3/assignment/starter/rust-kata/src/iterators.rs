//! E3.C — Iterators and closures

#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    pub value: u64,
    pub address: String,
}

/// TODO: Sum values of outputs whose address starts with prefix.
pub fn sum_for_prefix(_outputs: &[Output], _prefix: &str) -> u64 {
    todo!("implement sum_for_prefix")
}

/// TODO: Return addresses with value > min, sorted alphabetically.
pub fn rich_addresses(_outputs: &[Output], _min: u64) -> Vec<String> {
    todo!("implement rich_addresses")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Output> {
        vec![
            Output {
                value: 50,
                address: "alice".into(),
            },
            Output {
                value: 200,
                address: "bob".into(),
            },
            Output {
                value: 75,
                address: "alice-change".into(),
            },
        ]
    }

    #[test]
    fn prefix_sum() {
        assert_eq!(sum_for_prefix(&sample(), "alice"), 125);
    }

    #[test]
    fn rich_sorted() {
        assert_eq!(rich_addresses(&sample(), 100), vec!["bob".to_string()]);
    }
}
