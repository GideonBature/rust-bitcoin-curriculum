use std::fmt;

use serde::{Deserialize, Serialize};

use crate::U256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Hash(U256);

impl Hash {
    /// TODO Week 4: CBOR-serialize `data`, hash with `sha256` crate (book pp. 177–179).
    pub fn hash<T: Serialize>(_data: &T) -> Self {
        todo!("Week 4: implement Hash::hash")
    }

    /// TODO Week 4: return true when self.0 <= target (book p. 179).
    pub fn matches_target(&self, _target: U256) -> bool {
        todo!("Week 4: implement Hash::matches_target")
    }

    pub fn zero() -> Self {
        Hash(U256::zero())
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:x}", self.0)
    }
}
