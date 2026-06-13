//! Miner library — binary in `main.rs`.

use btclib::types::Block;
use btclib::error::Result;

/// TODO Week 6: brute-force nonce until header hash matches chain target.
pub fn mine_block(mut block: Block, step: u64) -> Result<Block> {
    let _ = step;
    todo!("Week 6: implement mine_block")
}
