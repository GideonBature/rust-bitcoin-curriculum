//! TODO Week 4: secp256k1 keys via `k256` + `ecdsa` (book pp. 175–176).

use serde::{Deserialize, Serialize};

use crate::error::Result;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicKey;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivateKey;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature;

impl PrivateKey {
    pub fn generate() -> Result<Self> {
        todo!("Week 4: implement PrivateKey::generate")
    }

    pub fn public_key(&self) -> Result<PublicKey> {
        todo!("Week 4: implement public_key")
    }

    pub fn sign(&self, _message: &[u8]) -> Result<Signature> {
        todo!("Week 4: implement sign")
    }
}

impl PublicKey {
    pub fn verify(&self, _message: &[u8], _signature: &Signature) -> Result<bool> {
        todo!("Week 4: implement verify")
    }
}
