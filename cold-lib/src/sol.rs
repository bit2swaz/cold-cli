use crate::ColdWalletError;
use ed25519_dalek::{SigningKey, VerifyingKey};
use hmac::{Hmac, Mac};
use sha2::Sha512;

type HmacSha512 = Hmac<Sha512>;

fn slip10_derive_path(seed: &[u8], path: &[u32]) -> Result<[u8; 32], ColdWalletError> {
    let mut mac = HmacSha512::new_from_slice(b"ed25519 seed")
        .map_err(|e| ColdWalletError::CryptoError(format!("hmac error: {}", e)))?;
    mac.update(seed);
    let result = mac.finalize().into_bytes();
    let mut key = [0u8; 32];
    key.copy_from_slice(&result[..32]);
    let mut chain_code = [0u8; 32];
    chain_code.copy_from_slice(&result[32..]);
    for &index in path {
        let hardened_index = index | 0x8000_0000;
        let mut mac = HmacSha512::new_from_slice(&chain_code)
            .map_err(|e| ColdWalletError::CryptoError(format!("hmac error: {}", e)))?;
        mac.update(&[0x00]);
        mac.update(&key);
        mac.update(&hardened_index.to_be_bytes());
        let result = mac.finalize().into_bytes();
        key.copy_from_slice(&result[..32]);
        chain_code.copy_from_slice(&result[32..]);
    }
    Ok(key)
}

pub fn derive_sol_account(seed: &[u8], index: u32) -> Result<(String, String), ColdWalletError> {
    let path = [44, 501, index, 0];
    let private_key_bytes = slip10_derive_path(seed, &path)?;
    let hex_private_key = hex::encode(private_key_bytes);
    let signing_key = SigningKey::from_bytes(&private_key_bytes);
    let verifying_key: VerifyingKey = signing_key.verifying_key();
    let public_key_bytes = verifying_key.to_bytes();
    let base58_public_key = bs58::encode(public_key_bytes).into_string();
    Ok((base58_public_key, hex_private_key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::seed_from_mnemonic;

    #[test]
    fn test_derive_sol_account() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (public_key, private_key) = derive_sol_account(&seed, 0).expect("failed to derive account");
        assert_eq!(private_key.len(), 64);
        assert!(!public_key.is_empty());
        assert!(public_key.len() >= 32 && public_key.len() <= 44);
    }

    #[test]
    fn test_derive_multiple_accounts() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (pub0, priv0) = derive_sol_account(&seed, 0).expect("failed to derive account 0");
        let (pub1, priv1) = derive_sol_account(&seed, 1).expect("failed to derive account 1");
        assert_ne!(pub0, pub1);
        assert_ne!(priv0, priv1);
    }

    #[test]
    fn test_sol_vector() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (public_key, private_key) = derive_sol_account(&seed, 0).expect("failed to derive account");
        println!("derived SOL public key (base58): {}", public_key);
        println!("derived SOL private key (hex): {}", private_key);
        assert!(!public_key.is_empty(), "public key should not be empty");
        assert!(public_key.len() >= 32 && public_key.len() <= 44, "public key should be valid base58");
        assert_eq!(private_key.len(), 64, "private key should be 64 hex characters");
    }

    #[test]
    fn test_solana_interop() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (pub0, _priv0) = derive_sol_account(&seed, 0).expect("failed to derive account 0");
        let (pub1, _priv1) = derive_sol_account(&seed, 1).expect("failed to derive account 1");
        let (pub2, _priv2) = derive_sol_account(&seed, 2).expect("failed to derive account 2");
        println!("solana interop test:");
        println!("  index 0: {}", pub0);
        println!("  index 1: {}", pub1);
        println!("  index 2: {}", pub2);
        assert_ne!(pub0, pub1, "index 0 and 1 should be different");
        assert_ne!(pub1, pub2, "index 1 and 2 should be different");
        assert_ne!(pub0, pub2, "index 0 and 2 should be different");
    }

    #[test]
    fn test_phantom_compatibility() {
        let mnemonic = "supreme lava canvas loud flee useful tourist chase where cereal vivid try";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (pub0, _priv0) = derive_sol_account(&seed, 0).expect("failed to derive account 0");
        let (pub1, _priv1) = derive_sol_account(&seed, 1).expect("failed to derive account 1");
        let (pub2, _priv2) = derive_sol_account(&seed, 2).expect("failed to derive account 2");
        let expected_addresses = [
            "Dota6gPTMao785ZR2Z3KuWCTTmFMSAXqdZkQF2i9Q2jx",
            "Vg2ofR1cDtrKnTse7sCw2AHJWzwLAj9dfmspjQFsvy8",
            "2VwRX1csLmLp6WWwvg9Cx6AaVVstXAmqdiU6XsdkqEup",
        ];
        println!("phantom compatibility test:");
        println!("  index 0: {} (expected: {})", pub0, expected_addresses[0]);
        println!("  index 1: {} (expected: {})", pub1, expected_addresses[1]);
        println!("  index 2: {} (expected: {})", pub2, expected_addresses[2]);
        assert_eq!(pub0, expected_addresses[0], "index 0 address should match Phantom");
        assert_eq!(pub1, expected_addresses[1], "index 1 address should match Phantom");
        assert_eq!(pub2, expected_addresses[2], "index 2 address should match Phantom");
    }
}
