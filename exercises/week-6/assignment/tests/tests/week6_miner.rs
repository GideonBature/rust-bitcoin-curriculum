use btclib::network::Message;
use btclib::sha256::Hash;
use btclib::types::{Block, BlockHeader};
use btclib::util::MerkleRoot;
use btclib::U256;

#[test]
fn message_roundtrip_ping() {
    let msg = Message::Ping;
    let bytes = msg.encode().expect("encode");
    let decoded = Message::decode(&bytes).expect("decode");
    assert_eq!(decoded, msg);
}

#[test]
fn message_roundtrip_block_template() {
    let msg = Message::BlockTemplate(vec![1, 2, 3]);
    let bytes = msg.encode().unwrap();
    let decoded = Message::decode(&bytes).unwrap();
    assert_eq!(decoded, msg);
}

#[test]
fn message_rejects_truncated_buffer() {
    assert!(Message::decode(&[0, 0, 0, 5, 1]).is_err());
}

#[test]
fn miner_finds_nonce_for_easy_target() {
    let block = Block {
        header: BlockHeader {
            timestamp: chrono::Utc::now(),
            nonce: 0,
            prev_block_hash: Hash::zero(),
            merkle_root: MerkleRoot,
            target: U256::MAX,
        },
        transactions: vec![],
    };
    let mined = miner::mine_block(block, 1).expect("mine");
    assert!(mined.header.hash().matches_target(U256::MAX));
}
