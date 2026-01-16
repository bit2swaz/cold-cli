use bip39::{Mnemonic, Language};
use crate::ColdWalletError;

pub fn generate_mnemonic() -> Result<String, ColdWalletError> {
    let mnemonic = Mnemonic::generate(12)?;
    Ok(mnemonic.to_string())
}

pub fn seed_from_mnemonic(
    mnemonic: &str,
    passphrase: Option<&str>,
) -> Result<Vec<u8>, ColdWalletError> {
    let mnemonic = Mnemonic::parse_in(Language::English, mnemonic)?;
    let passphrase = passphrase.unwrap_or("");
    let seed = mnemonic.to_seed(passphrase);
    Ok(seed.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_mnemonic() {
        let mnemonic = generate_mnemonic().expect("failed to generate mnemonic");
        let words: Vec<&str> = mnemonic.split_whitespace().collect();
        assert_eq!(words.len(), 12, "mnemonic should have 12 words");
    }

    #[test]
    fn test_seed_from_mnemonic() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        assert_eq!(seed.len(), 64, "seed should be 64 bytes");
    }

    #[test]
    fn test_seed_with_passphrase() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed_no_pass = seed_from_mnemonic(mnemonic, None).expect("failed to derive seed");
        let seed_with_pass = seed_from_mnemonic(mnemonic, Some("test")).expect("failed to derive seed");
        assert_ne!(seed_no_pass, seed_with_pass, "seeds should differ with different passphrases");
        assert_eq!(seed_with_pass.len(), 64, "seed should be 64 bytes");
    }

    #[test]
    fn test_mnemonic_integrity() {
        let generated = generate_mnemonic().expect("failed to generate mnemonic");
        let words: Vec<&str> = generated.split_whitespace().collect();
        assert_eq!(words.len(), 12, "generated mnemonic should have 12 words");
        let test_mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let seed = seed_from_mnemonic(test_mnemonic, None).expect("failed to derive seed");
        let seed_hex = hex::encode(&seed);
        let expected_seed = "5eb00bbddcf069084889a8ab9155568165f5c453ccb85e70811aaed6f6da5fc19a5ac40b389cd370d086206dec8aa6c43daea6690f20ad3d8d48b2d2ce9e38e4";
        assert_eq!(seed_hex, expected_seed, "seed should match bip39 test vector");
    }
}