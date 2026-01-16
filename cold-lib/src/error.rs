use thiserror::Error;

#[derive(Debug, Error)]
pub enum ColdWalletError {
    #[error("mnemonic error: {0}")]
    MnemonicError(#[from] bip39::Error),

    #[error("i/o error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("serialization error: {0}")]
    SerializationError(#[from] bincode::Error),

    #[error("cryptographic error: {0}")]
    CryptoError(String),
}
