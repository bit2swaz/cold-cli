use crate::{ColdWalletError, eth, sol, keys};
use serde::{Serialize, Deserialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoinType {
    Ethereum,
    Solana,
}

#[derive(Debug, Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct Account {
    #[zeroize(skip)]
    pub coin: String,
    #[zeroize(skip)]
    pub index: u32,
    #[zeroize(skip)]
    pub public_address: String,
    pub private_key: String,
}

#[derive(Debug, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct WalletOutput {
    pub mnemonic: String,
    pub accounts: Vec<Account>,
}

pub fn generate_wallet(count: u32, coins: Vec<CoinType>) -> Result<WalletOutput, ColdWalletError> {
    let mnemonic = keys::generate_mnemonic()?;
    let seed = keys::seed_from_mnemonic(&mnemonic, None)?;
    let mut accounts = Vec::new();
    for coin in coins {
        for index in 0..count {
            let account = match coin {
                CoinType::Ethereum => {
                    let (private_key, public_address) = eth::derive_eth_account(&seed, index)?;
                    Account {
                        coin: "Ethereum".to_string(),
                        index,
                        public_address,
                        private_key,
                    }
                }
                CoinType::Solana => {
                    let (public_address, private_key) = sol::derive_sol_account(&seed, index)?;
                    Account {
                        coin: "Solana".to_string(),
                        index,
                        public_address,
                        private_key,
                    }
                }
            };
            accounts.push(account);
        }
    }
    Ok(WalletOutput {
        mnemonic,
        accounts,
    })
}

pub fn restore_wallet(
    mnemonic: &str,
    passphrase: Option<&str>,
    count: u32,
    coins: Vec<CoinType>,
) -> Result<WalletOutput, ColdWalletError> {
    let seed = keys::seed_from_mnemonic(mnemonic, passphrase)?;
    let mut accounts = Vec::new();
    for coin in coins {
        for index in 0..count {
            let account = match coin {
                CoinType::Ethereum => {
                    let (private_key, public_address) = eth::derive_eth_account(&seed, index)?;
                    Account {
                        coin: "Ethereum".to_string(),
                        index,
                        public_address,
                        private_key,
                    }
                }
                CoinType::Solana => {
                    let (public_address, private_key) = sol::derive_sol_account(&seed, index)?;
                    Account {
                        coin: "Solana".to_string(),
                        index,
                        public_address,
                        private_key,
                    }
                }
            };
            accounts.push(account);
        }
    }
    Ok(WalletOutput {
        mnemonic: mnemonic.to_string(),
        accounts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_wallet_ethereum() {
        let coins = vec![CoinType::Ethereum];
        let wallet = generate_wallet(2, coins).expect("failed to generate wallet");
        assert_eq!(wallet.accounts.len(), 2);
        assert_eq!(wallet.accounts[0].coin, "Ethereum");
        assert_eq!(wallet.accounts[0].index, 0);
        assert_eq!(wallet.accounts[1].index, 1);
        assert_ne!(wallet.accounts[0].private_key, wallet.accounts[1].private_key);
        assert_ne!(wallet.accounts[0].public_address, wallet.accounts[1].public_address);
        let words: Vec<&str> = wallet.mnemonic.split_whitespace().collect();
        assert_eq!(words.len(), 12);
    }

    #[test]
    fn test_generate_wallet_solana() {
        let coins = vec![CoinType::Solana];
        let wallet = generate_wallet(2, coins).expect("failed to generate wallet");
        assert_eq!(wallet.accounts.len(), 2);
        assert_eq!(wallet.accounts[0].coin, "Solana");
        assert_eq!(wallet.accounts[0].index, 0);
        assert_eq!(wallet.accounts[1].index, 1);
        assert_ne!(wallet.accounts[0].private_key, wallet.accounts[1].private_key);
        assert_ne!(wallet.accounts[0].public_address, wallet.accounts[1].public_address);
    }

    #[test]
    fn test_generate_wallet_multi_coin() {
        let coins = vec![CoinType::Ethereum, CoinType::Solana];
        let wallet = generate_wallet(3, coins).expect("failed to generate wallet");
        assert_eq!(wallet.accounts.len(), 6);
        assert_eq!(wallet.accounts[0].coin, "Ethereum");
        assert_eq!(wallet.accounts[1].coin, "Ethereum");
        assert_eq!(wallet.accounts[2].coin, "Ethereum");
        assert_eq!(wallet.accounts[3].coin, "Solana");
        assert_eq!(wallet.accounts[4].coin, "Solana");
        assert_eq!(wallet.accounts[5].coin, "Solana");
    }

    #[test]
    fn test_zeroize_on_drop() {
        {
            let coins = vec![CoinType::Ethereum];
            let wallet = generate_wallet(1, coins).expect("failed to generate wallet");
            assert!(!wallet.mnemonic.is_empty());
            assert!(!wallet.accounts[0].private_key.is_empty());
        }
    }

    #[test]
    fn test_zeroize_behavior() {
        let account = Account {
            coin: "Test".to_string(),
            index: 0,
            public_address: "0x1234567890".to_string(),
            private_key: "secret_key_data".to_string(),
        };
        let mut wallet = WalletOutput {
            mnemonic: "test mnemonic words here".to_string(),
            accounts: vec![account.clone()],
        };
        let original_private_key = wallet.accounts[0].private_key.clone();
        let original_mnemonic = wallet.mnemonic.clone();
        let original_coin = wallet.accounts[0].coin.clone();
        let original_index = wallet.accounts[0].index;
        let original_address = wallet.accounts[0].public_address.clone();
        assert_eq!(original_private_key, "secret_key_data");
        assert_eq!(original_mnemonic, "test mnemonic words here");
        assert!(!wallet.mnemonic.is_empty());
        assert!(!wallet.accounts[0].private_key.is_empty());
        wallet.zeroize();
        assert_eq!(wallet.mnemonic, "");
        let mut test_account = Account {
            coin: "Test2".to_string(),
            index: 1,
            public_address: "0xABCDEF".to_string(),
            private_key: "another_secret".to_string(),
        };
        assert_eq!(test_account.private_key, "another_secret");
        assert_eq!(test_account.coin, "Test2");
        test_account.zeroize();
        assert_eq!(test_account.private_key, "");
        assert_eq!(test_account.coin, "Test2");
        assert_eq!(test_account.index, 1);
        assert_eq!(test_account.public_address, "0xABCDEF");
        assert_eq!(original_private_key, "secret_key_data");
        assert_eq!(original_mnemonic, "test mnemonic words here");
        assert_eq!(original_coin, "Test");
        assert_eq!(original_index, 0);
        assert_eq!(original_address, "0x1234567890");
    }

    #[test]
    fn test_restore_wallet() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let coins = vec![CoinType::Ethereum, CoinType::Solana];
        let wallet = restore_wallet(mnemonic, None, 2, coins).expect("failed to restore wallet");
        assert_eq!(wallet.mnemonic, mnemonic);
        assert_eq!(wallet.accounts.len(), 4);
        assert_eq!(wallet.accounts[0].coin, "Ethereum");
        assert_eq!(wallet.accounts[2].coin, "Solana");
        let wallet2 = restore_wallet(mnemonic, None, 2, vec![CoinType::Ethereum, CoinType::Solana])
            .expect("failed to restore wallet second time");
        assert_eq!(wallet.accounts[0].private_key, wallet2.accounts[0].private_key);
        assert_eq!(wallet.accounts[0].public_address, wallet2.accounts[0].public_address);
    }

    #[test]
    fn test_restore_with_passphrase() {
        let mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let wallet1 = restore_wallet(mnemonic, None, 1, vec![CoinType::Ethereum])
            .expect("failed to restore without passphrase");
        let wallet2 = restore_wallet(mnemonic, Some("test123"), 1, vec![CoinType::Ethereum])
            .expect("failed to restore with passphrase");
        assert_ne!(wallet1.accounts[0].private_key, wallet2.accounts[0].private_key);
        assert_ne!(wallet1.accounts[0].public_address, wallet2.accounts[0].public_address);
    }
}