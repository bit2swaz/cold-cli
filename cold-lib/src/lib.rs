pub mod error;
pub mod keys;
pub mod eth;
pub mod sol;
pub mod wallet;
pub mod tx;

pub use error::ColdWalletError;
pub use wallet::{Account, WalletOutput, CoinType, generate_wallet, restore_wallet};
pub use tx::{MockTransaction, sign_payload};

pub fn hello() -> &'static str {
    "cold-lib loaded"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_formatting() {
        let error = ColdWalletError::CryptoError("test crypto failure".to_string());
        let error_msg = format!("{}", error);
        assert_eq!(error_msg, "cryptographic error: test crypto failure");
        println!("Error: {}", error);
        assert!(error_msg.contains("cryptographic error"));
        assert!(error_msg.contains("test crypto failure"));
    }
}
