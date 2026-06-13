//! E3.A — Structs, enums, traits, static vs dynamic dispatch

pub enum ValidationState {
    Pending,
    Valid,
    Invalid(String),
}

pub struct BlockStub {
    pub height: u64,
    pub hash_hex: String,
}

pub trait Describable {
    fn describe(&self) -> String;
}

impl Describable for BlockStub {
    fn describe(&self) -> String {
        format!("block {} at {}", self.hash_hex, self.height)
    }
}

/// TODO: Implement using static dispatch (impl Trait or generic bound).
pub fn describe_static<T: Describable>(_item: &T) -> String {
    todo!("implement static dispatch")
}

/// TODO: Implement using dynamic dispatch (trait object).
pub fn describe_dynamic(_item: &dyn Describable) -> String {
    todo!("implement dynamic dispatch")
}

/// TODO: Return ValidationState using pattern matching on input.
pub fn validate_height(_height: u64) -> ValidationState {
    todo!("implement validate_height")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_rejects_zero() {
        match validate_height(0) {
            ValidationState::Invalid(_) => {}
            _ => panic!("expected invalid"),
        }
    }

    #[test]
    fn describe_works() {
        let b = BlockStub {
            height: 1,
            hash_hex: "abc".into(),
        };
        assert!(describe_static(&b).contains("abc"));
        assert!(describe_dynamic(&b).contains("abc"));
    }
}
