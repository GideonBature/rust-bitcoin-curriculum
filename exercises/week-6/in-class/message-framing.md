# Message Framing Exercise (IC6.2)

Protocol: **4-byte big-endian length prefix** + **CBOR payload**

```
┌────────────┬──────────────────────┐
│ len: u32   │ ciborium bytes       │
└────────────┴──────────────────────┘
```

## TODO in your miner

```rust
pub fn encode_message(msg: &Message) -> Result<Vec<u8>, Error> {
    // 1. ciborium::into_writer(msg, &mut payload)
    // 2. prepend (payload.len() as u32).to_be_bytes()
    todo!()
}

pub fn decode_message(bytes: &[u8]) -> Result<Message, Error> {
    // 1. read u32 length from first 4 bytes
    // 2. ciborium::from_reader(&bytes[4..4+len])
    todo!()
}
```

## Test

- Round-trip `Message::BlockTemplate(...)` 
- Reject truncated buffer
- Reject length larger than remaining bytes
