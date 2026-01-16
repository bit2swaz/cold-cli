use crate::{ColdWalletError, wallet::CoinType};
use serde::{Serialize, Deserialize};
use k256::ecdsa::{SigningKey as EthSigningKey, Signature as EthSignature, signature::Signer};
use ed25519_dalek::{SigningKey as SolSigningKey, Signature as SolSignature};
use sha3::{Keccak256, Digest};

#[cfg(test)]
use k256::ecdsa::{VerifyingKey as EthVerifyingKey, signature::Verifier};
#[cfg(test)]
use ed25519_dalek::VerifyingKey as SolVerifyingKey;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MockTransaction {
    pub to: String,
    pub amount: u64,
    pub nonce: u64,
}

impl MockTransaction {
    pub fn to_bytes(&self) -> Result<Vec<u8>, ColdWalletError> {
        bincode::serialize(self)
            .map_err(|e| ColdWalletError::SerializationError(e))
    }
}

pub fn sign_payload(
    private_key_hex: &str,
    coin: CoinType,
    payload: &[u8],
) -> Result<String, ColdWalletError> {
    match coin {
        CoinType::Ethereum => {
            let key_bytes = hex::decode(private_key_hex)
                .map_err(|e| ColdWalletError::CryptoError(format!("failed to decode hex key: {}", e)))?;
            
            let signing_key = EthSigningKey::from_slice(&key_bytes)
                .map_err(|e| ColdWalletError::CryptoError(format!("failed to create signing key: {}", e)))?;
            
            let mut hasher = Keccak256::new();
            hasher.update(payload);
            let hash = hasher.finalize();
            
            let signature: EthSignature = signing_key.sign(&hash);
            
            Ok(hex::encode(signature.to_bytes()))
        }
        CoinType::Solana => {
            let key_bytes = hex::decode(private_key_hex)
                .map_err(|e| ColdWalletError::CryptoError(format!("failed to decode hex key: {}", e)))?;
            
            if key_bytes.len() != 32 {
                return Err(ColdWalletError::CryptoError(
                    format!("invalid key length for ed25519: expected 32, got {}", key_bytes.len())
                ));
            }
            
            let key_array: [u8; 32] = key_bytes.try_into()
                .map_err(|_| ColdWalletError::CryptoError("failed to convert key bytes".to_string()))?;
            let signing_key = SolSigningKey::from_bytes(&key_array);
            
            let signature: SolSignature = signing_key.sign(payload);
            
            Ok(hex::encode(signature.to_bytes()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::seed_from_mnemonic;
    use crate::{eth, sol};

    #[test]
    fn test_mock_transaction_serialization() {
        let tx = MockTransaction {
            to: "0x1234567890abcdef".to_string(),
            amount: 1000,
            nonce: 42,
        };
        
        let bytes = tx.to_bytes().expect("failed to serialize transaction");
        assert!(!bytes.is_empty());
        
        let deserialized: MockTransaction = bincode::deserialize(&bytes)
            .expect("failed to deserialize transaction");
        assert_eq!(deserialized.to, tx.to);
        assert_eq!(deserialized.amount, tx.amount);
        assert_eq!(deserialized.nonce, tx.nonce);
    }

    #[test]
    fn test_sign_payload_ethereum() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (private_key, _address) = eth::derive_eth_account(&seed, 0).expect("failed to derive account");
        
        // create a mock transaction
        let tx = MockTransaction {
            to: "0xRecipientAddress".to_string(),
            amount: 500,
            nonce: 1,
        };
        
        let payload = tx.to_bytes().expect("failed to serialize transaction");
        
        // sign the payload
        let signature = sign_payload(&private_key, CoinType::Ethereum, &payload)
            .expect("failed to sign payload");
        
        assert_eq!(signature.len(), 128);
        assert!(hex::decode(&signature).is_ok());
    }

    #[test]
    fn test_sign_payload_solana() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (_address, private_key) = sol::derive_sol_account(&seed, 0).expect("failed to derive account");
        
        // create a mock transaction
        let tx = MockTransaction {
            to: "SolanaRecipientAddress".to_string(),
            amount: 250,
            nonce: 2,
        };
        
        let payload = tx.to_bytes().expect("failed to serialize transaction");
        
        // sign the payload
        let signature = sign_payload(&private_key, CoinType::Solana, &payload)
            .expect("failed to sign payload");
        
        assert_eq!(signature.len(), 128);
        assert!(hex::decode(&signature).is_ok());
    }

    #[test]
    fn test_sign_payload_different_payloads() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (eth_key, _) = eth::derive_eth_account(&seed, 0).expect("failed to derive account");
        
        // create two diff transactions
        let tx1 = MockTransaction {
            to: "0xAddress1".to_string(),
            amount: 100,
            nonce: 1,
        };
        let tx2 = MockTransaction {
            to: "0xAddress2".to_string(),
            amount: 200,
            nonce: 2,
        };
        
        let payload1 = tx1.to_bytes().expect("failed to serialize tx1");
        let payload2 = tx2.to_bytes().expect("failed to serialize tx2");
        
        let sig1 = sign_payload(&eth_key, CoinType::Ethereum, &payload1)
            .expect("failed to sign payload1");
        let sig2 = sign_payload(&eth_key, CoinType::Ethereum, &payload2)
            .expect("failed to sign payload2");
        
        assert_ne!(sig1, sig2);
    }

    #[test]
    fn test_payload_serialization() {
        let tx = MockTransaction {
            to: "alice".to_string(),
            amount: 100,
            nonce: 1,
        };
        
        let bytes = tx.to_bytes().expect("failed to serialize transaction");
        
        assert_eq!(bytes.len(), 29, "expected 29 bytes: 8 (str len) + 5 (alice) + 8 (amount) + 8 (nonce)");
        
        let deserialized: MockTransaction = bincode::deserialize(&bytes)
            .expect("failed to deserialize");
        assert_eq!(deserialized.to, "alice");
        assert_eq!(deserialized.amount, 100);
        assert_eq!(deserialized.nonce, 1);
        
        let tx2 = MockTransaction {
            to: "bob".to_string(),
            amount: 200,
            nonce: 2,
        };
        let bytes2 = tx2.to_bytes().expect("failed to serialize");
        assert_eq!(bytes2.len(), 27);
    }

    #[test]
    fn test_eth_signing_verification() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (private_key_hex, _address) = eth::derive_eth_account(&seed, 0).expect("failed to derive account");
        
        let payload = b"test message for ethereum signing";
        
        let signature_hex = sign_payload(&private_key_hex, CoinType::Ethereum, payload)
            .expect("failed to sign payload");
        
        let key_bytes = hex::decode(&private_key_hex).expect("failed to decode private key");
        let signing_key = EthSigningKey::from_slice(&key_bytes).expect("failed to create signing key");
        let verifying_key: EthVerifyingKey = *signing_key.verifying_key();
        
        let mut hasher = Keccak256::new();
        hasher.update(payload);
        let hash = hasher.finalize();
        
        let signature_bytes = hex::decode(&signature_hex).expect("failed to decode signature");
        let signature = EthSignature::from_slice(&signature_bytes).expect("failed to parse signature");
        
        assert!(verifying_key.verify(&hash, &signature).is_ok(), "signature verification failed");
    }

    #[test]
    fn test_sol_signing_verification() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let (_address, private_key_hex) = sol::derive_sol_account(&seed, 0).expect("failed to derive account");
        
        let payload = b"test message for solana signing";
        
        let signature_hex = sign_payload(&private_key_hex, CoinType::Solana, payload)
            .expect("failed to sign payload");
        
        let key_bytes = hex::decode(&private_key_hex).expect("failed to decode private key");
        let key_array: [u8; 32] = key_bytes.try_into().expect("invalid key length");
        let signing_key = SolSigningKey::from_bytes(&key_array);
        let verifying_key: SolVerifyingKey = signing_key.verifying_key();
        
        let signature_bytes = hex::decode(&signature_hex).expect("failed to decode signature");
        let signature = SolSignature::from_slice(&signature_bytes).expect("failed to parse signature");
        
        assert!(verifying_key.verify(payload, &signature).is_ok(), "signature verification failed");
    }
}
