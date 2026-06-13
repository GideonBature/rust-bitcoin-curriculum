use serde::{Deserialize, Serialize};

use crate::crypto::{PublicKey, Signature};
use crate::sha256::Hash;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransactionInput {
    pub prev_transaction_hash: Hash,
    pub prev_output_index: u64,
    pub signature: Signature,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransactionOutput {
    pub value: u64,
    pub recipient: PublicKey,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Transaction {
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
}

impl Transaction {
    pub fn hash(&self) -> Hash {
        Hash::hash(self)
    }
}
