use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::sha256::Hash;
use crate::util::MerkleRoot;
use crate::U256;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockHeader {
    pub timestamp: DateTime<Utc>,
    pub nonce: u64,
    pub prev_block_hash: Hash,
    pub merkle_root: MerkleRoot,
    pub target: U256,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<super::Transaction>,
}

impl Block {
    pub fn hash(&self) -> Hash {
        Hash::hash(self)
    }
}
