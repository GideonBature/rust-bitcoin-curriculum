//! Wallet core — UI-agnostic logic (book pp. 354+).

use btclib::crypto::{PrivateKey, PublicKey};
use btclib::types::Transaction;
use btclib::error::Result;

pub struct Core {
    pub key: PrivateKey,
}

impl Core {
    pub fn new(key: PrivateKey) -> Self {
        Self { key }
    }

    /// TODO Week 8: sum UTXOs belonging to this wallet's public key.
    pub fn balance_sats(&self) -> Result<u64> {
        todo!("Week 8: implement balance_sats")
    }

    /// TODO Week 8: build and sign a transaction sending `amount` to `to`.
    pub fn send(&self, _to: &PublicKey, _amount: u64) -> Result<Transaction> {
        todo!("Week 8: implement send")
    }
}
