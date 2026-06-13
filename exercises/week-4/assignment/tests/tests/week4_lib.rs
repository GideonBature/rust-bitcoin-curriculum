//! Week 4 automated checks for `btclib` (`exercises/cohort-workspace/lib`).

use btclib::crypto::{PrivateKey, Signature};
use btclib::sha256::Hash;
use btclib::types::{Block, BlockHeader, Blockchain, Transaction};
use btclib::U256;

#[test]
fn hash_is_deterministic() {
    let a = Hash::hash(&"cohort");
    let b = Hash::hash(&"cohort");
    assert_eq!(a, b);
}

#[test]
fn hash_differs_for_different_inputs() {
    let a = Hash::hash(&"a");
    let b = Hash::hash(&"b");
    assert_ne!(a, b);
}

#[test]
fn matches_target_easy_difficulty() {
    let target = U256::MAX;
    let h = Hash::hash(&0u64);
    assert!(h.matches_target(target));
}

#[test]
fn sign_and_verify_roundtrip() {
    let sk = PrivateKey::generate().expect("generate key");
    let pk = sk.public_key().expect("public key");
    let msg = b"bitshala-week4";
    let sig = sk.sign(msg).expect("sign");
    assert!(pk.verify(msg, &sig).expect("verify"));
}

#[test]
fn verify_rejects_tampered_message() {
    let sk = PrivateKey::generate().unwrap();
    let pk = sk.public_key().unwrap();
    let sig = sk.sign(b"original").unwrap();
    assert!(!pk.verify(b"tampered", &sig).unwrap());
}

#[test]
fn core_types_compile_and_construct() {
    let _chain = Blockchain::new();
    let _tx = Transaction {
        inputs: vec![],
        outputs: vec![],
    };
    let _header = BlockHeader {
        timestamp: chrono::Utc::now(),
        nonce: 0,
        prev_block_hash: Hash::zero(),
        merkle_root: btclib::util::MerkleRoot,
        target: U256::MAX,
    };
    let _block = Block {
        header: _header,
        transactions: vec![],
    };
}
