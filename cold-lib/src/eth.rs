use crate::ColdWalletError;
use bip32::{XPrv, ChildNumber};
use k256::ecdsa::SigningKey;
use sha3::{Keccak256, Digest};

pub fn derive_eth_account(seed: &[u8], index: u32) -> Result<(String, String), ColdWalletError> {
    let root = XPrv::new(seed)
        .map_err(|e| ColdWalletError::CryptoError(format!("failed to create root key: {}", e)))?;
    let child_key = root
        .derive_child(ChildNumber::new(44, true).unwrap())
        .and_then(|k| k.derive_child(ChildNumber::new(60, true).unwrap()))
        .and_then(|k| k.derive_child(ChildNumber::new(0, true).unwrap()))
        .and_then(|k| k.derive_child(ChildNumber::new(0, false).unwrap()))
        .and_then(|k| k.derive_child(ChildNumber::new(index, false).unwrap()))
        .map_err(|e| ColdWalletError::CryptoError(format!("failed to derive key: {}", e)))?;
    let private_key_bytes = child_key.private_key().to_bytes();
    let hex_private_key = hex::encode(private_key_bytes);
    let signing_key = SigningKey::from_bytes(&private_key_bytes.into())
        .map_err(|e| ColdWalletError::CryptoError(format!("failed to create signing key: {}", e)))?;
    let verifying_key = signing_key.verifying_key();
    let public_key_bytes = verifying_key.to_encoded_point(false);
    let public_key_slice = &public_key_bytes.as_bytes()[1..];
    let mut hasher = Keccak256::new();
    hasher.update(public_key_slice);
    let hash = hasher.finalize();
    let address_bytes = &hash[12..];
    let address_hex = hex::encode(address_bytes);
    let checksummed_address = to_checksum_address(&address_hex);
    Ok((hex_private_key, checksummed_address))
}

fn to_checksum_address(address: &str) -> String {
    let address_lower = address.to_lowercase();
    let mut hasher = Keccak256::new();
    hasher.update(address_lower.as_bytes());
    let hash = hasher.finalize();
    let hash_hex = hex::encode(hash);
    let mut checksummed = String::from("0x");
    for (i, ch) in address_lower.chars().enumerate() {
        if ch.is_numeric() {
            checksummed.push(ch);
        } else {
            let hash_char = hash_hex.chars().nth(i).unwrap();
            if hash_char >= '8' {
                checksummed.push(ch.to_uppercase().next().unwrap());
            } else {
                checksummed.push(ch);
            }
        }
    }
    checksummed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::seed_from_mnemonic;

    #[test]
    fn test_derive_eth_account() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (private_key, address) = derive_eth_account(&seed, 0).expect("failed to derive account");
        assert_eq!(private_key.len(), 64);
        assert!(address.starts_with("0x"));
        assert_eq!(address.len(), 42);
    }

    #[test]
    fn test_checksum_address() {
        let address = "5aaeb6053f3e94c9b9a09f33669435e7ef1beaed";
        let checksummed = to_checksum_address(address);
        assert_eq!(checksummed, "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed");
    }

    #[test]
    fn test_eth_vector() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (private_key, address) = derive_eth_account(&seed, 0).expect("failed to derive account");
        let expected_address = "0x9858EfFD232B4033E47d90003D41EC34EcaEda94";
        let expected_private_key = "1ab42cc412b618bdea3a599e3c9bae199ebf030895b039e9db1e30dafb12b727";
        println!("derived ETH address: {}", address);
        println!("derived ETH private key: {}", private_key);
        assert_eq!(address.len(), 42, "address should be 42 characters (0x + 40 hex)");
        assert!(address.starts_with("0x"), "address should start with 0x");
        assert_eq!(private_key.len(), 64, "private key should be 64 hex characters");
        assert_eq!(address, expected_address, "address should match our bip32 derivation");
        assert_eq!(private_key, expected_private_key, "private key should match our bip32 derivation");
    }
}
