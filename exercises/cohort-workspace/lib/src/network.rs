use serde::{Deserialize, Serialize};

/// TODO Week 6+: network messages with CBOR framing (book pp. 277+).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Message {
    Ping,
    BlockTemplate(Vec<u8>),
    SubmitBlock(Vec<u8>),
}

impl Message {
    /// TODO Week 6: 4-byte big-endian length prefix + CBOR body.
    pub fn encode(&self) -> crate::error::Result<Vec<u8>> {
        todo!("Week 6: implement Message::encode")
    }

    pub fn decode(_bytes: &[u8]) -> crate::error::Result<Self> {
        todo!("Week 6: implement Message::decode")
    }
}
