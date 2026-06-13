use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{Block, Transaction, TransactionOutput};
use crate::error::{BtcError, Result};
use crate::sha256::Hash;
use crate::util::Saveable;
use crate::U256;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Blockchain {
    pub blocks: Vec<Block>,
    pub utxos: HashMap<Hash, (bool, TransactionOutput)>,
    pub target: U256,
}

impl Blockchain {
    pub fn new() -> Self {
        Self::default()
    }

    /// TODO Week 5: validate and append block; update UTXOs (book pp. 225+).
    pub fn add_block(&mut self, _block: Block) -> Result<()> {
        todo!("Week 5: implement Blockchain::add_block")
    }

    /// TODO Week 5: mine a block template (book p. 224+).
    pub fn mine_block(&mut self, _template: Block) -> Result<Block> {
        todo!("Week 5: implement Blockchain::mine_block")
    }
}

impl Saveable for Blockchain {
    fn load<I: std::io::Read>(_reader: I) -> Result<Self> {
        todo!("Week 5: implement Blockchain::load")
    }

    fn save<O: std::io::Write>(&self, _writer: O) -> Result<()> {
        todo!("Week 5: implement Blockchain::save")
    }
}
