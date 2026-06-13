//! Week 5 — blockchain logic in `exercises/cohort-workspace/lib`.

use btclib::sha256::Hash;
use btclib::types::{Block, Blockchain};
use btclib::U256;

#[test]
fn mine_block_finds_valid_nonce() {
    let mut chain = Blockchain::new();
    chain.target = U256::MAX;
    let template = Block {
        header: default_header(Hash::zero()),
        transactions: vec![],
    };
    let mined = chain.mine_block(template).expect("mine");
    assert!(mined.header.hash().matches_target(chain.target));
}

#[test]
fn add_block_extends_chain() {
    let mut chain = Blockchain::new();
    chain.target = U256::MAX;
    let block = chain
        .mine_block(Block {
            header: default_header(Hash::zero()),
            transactions: vec![],
        })
        .unwrap();
    chain.add_block(block).expect("add genesis");
    assert_eq!(chain.blocks.len(), 1);
}

#[test]
fn reject_invalid_prev_hash() {
    let mut chain = Blockchain::new();
    chain.target = U256::MAX;
    let mut bad = chain
        .mine_block(Block {
            header: default_header(Hash::zero()),
            transactions: vec![],
        })
        .unwrap();
    bad.header.prev_block_hash = Hash::hash(&"wrong");
    assert!(chain.add_block(bad).is_err());
}

#[test]
fn blockchain_cbor_roundtrip() {
    use btclib::util::Saveable;
    let mut chain = Blockchain::new();
    chain.target = U256::MAX;
    let block = chain
        .mine_block(Block {
            header: default_header(Hash::zero()),
            transactions: vec![],
        })
        .unwrap();
    chain.add_block(block).unwrap();

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chain.cbor");
    chain.save_to_file(&path).expect("save");
    let loaded = Blockchain::load_from_file(&path).expect("load");
    assert_eq!(loaded.blocks.len(), chain.blocks.len());
}

fn default_header(prev: Hash) -> btclib::types::BlockHeader {
    btclib::types::BlockHeader {
        timestamp: chrono::Utc::now(),
        nonce: 0,
        prev_block_hash: prev,
        merkle_root: btclib::util::MerkleRoot,
        target: U256::MAX,
    }
}
