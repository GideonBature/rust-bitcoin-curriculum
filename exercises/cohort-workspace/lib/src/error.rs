use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BtcError {
    #[error("invalid transaction")]
    InvalidTransaction,
    #[error("invalid block")]
    InvalidBlock,
    #[error("invalid block header")]
    InvalidBlockHeader,
    #[error("invalid signature")]
    InvalidSignature,
    #[error("invalid public key")]
    InvalidPublicKey,
    #[error("not implemented")]
    NotImplemented,
}

pub type Result<T> = std::result::Result<T, BtcError>;
