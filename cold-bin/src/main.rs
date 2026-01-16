mod args;

use cold_lib::{generate_wallet, restore_wallet, sign_payload, MockTransaction, CoinType, WalletOutput};
use args::{Cli, Commands};
use clap::Parser;
use dialoguer::{MultiSelect, Input, Password};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::os::unix::fs::PermissionsExt;

fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Generate { count, coin, output_path, json } => {
            handle_generate(count, coin, output_path, json);
        }
        Commands::Sign { wallet_path, to, amount } => {
            handle_sign(wallet_path, to, amount);
        }
        Commands::Restore { mnemonic, count, coin, output_path } => {
            handle_restore(mnemonic, count, coin, output_path);
        }
    }
}

fn handle_generate(
    count: Option<u32>,
    coin: Option<Vec<String>>,
    output_path: Option<std::path::PathBuf>,
    json_flag: bool,
) {
    println!("cold wallet generator\n");
    
    let coins = if let Some(coin_list) = coin {
        parse_coin_types(&coin_list)
    } else {
        let coin_options = vec!["ethereum", "solana"];
        let selected = MultiSelect::new()
            .with_prompt("select coin types to generate")
            .items(&coin_options)
            .interact()
            .expect("failed to get coin selection");
        
        if selected.is_empty() {
            eprintln!("error: at least one coin type must be selected");
            std::process::exit(1);
        }
        
        selected.iter()
            .map(|&idx| match idx {
                0 => CoinType::Ethereum,
                1 => CoinType::Solana,
                _ => unreachable!(),
            })
            .collect()
    };
    
    let account_count = if let Some(c) = count {
        c
    } else {
        Input::<u32>::new()
            .with_prompt("how many accounts per coin type?")
            .default(1)
            .interact()
            .expect("failed to get account count")
    };
    
    let _passphrase = if count.is_none() {
        let pass = Password::new()
            .with_prompt("passphrase (optional, press enter to skip)")
            .allow_empty_password(true)
            .interact()
            .expect("failed to get passphrase");
        
        if pass.is_empty() {
            None
        } else {
            Some(pass)
        }
    } else {
        None
    };
    
    println!("\ngenerating wallet...");
    let wallet = generate_wallet(account_count, coins)
        .expect("failed to generate wallet");
    
    println!("wallet generated successfully!\n");
    println!("mnemonic (write this down!):");
    println!("   {}\n", wallet.mnemonic);
    
    println!("generated {} accounts:\n", wallet.accounts.len());
    for account in &wallet.accounts {
        println!("  {} [{}]:", account.coin, account.index);
        println!("    address: {}", account.public_address);
        if json_flag {
            println!("    private key: {}", account.private_key);
        }
        println!();
    }
    
    if let Some(path) = output_path {
        save_wallet(&wallet, &path)
            .expect("failed to save wallet");
        println!("wallet saved to: {}", path.display());
        println!("file permissions set to 0o600 (owner read/write only)");
    } else {
        println!("wallet not saved. use --output-path to save.");
    }
}

fn handle_sign(wallet_path: std::path::PathBuf, to: String, amount: u64) {
    println!("transaction signing\n");
    
    let wallet = load_wallet(&wallet_path)
        .expect("failed to load wallet");
    
    println!("loaded wallet with {} accounts", wallet.accounts.len());
    
    println!("\navailable accounts:");
    for (idx, account) in wallet.accounts.iter().enumerate() {
        println!("  [{}] {} {} - {}", 
            idx, 
            account.coin, 
            account.index, 
            account.public_address
        );
    }
    
    let account_idx: usize = Input::new()
        .with_prompt("select account index to sign with")
        .default(0)
        .interact()
        .expect("failed to get account selection");
    
    if account_idx >= wallet.accounts.len() {
        eprintln!("error: invalid account index");
        std::process::exit(1);
    }
    
    let account = &wallet.accounts[account_idx];
    
    let tx = MockTransaction {
        to: to.clone(),
        amount,
        nonce: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    };
    
    println!("\ntransaction details:");
    println!("  from: {}", account.public_address);
    println!("  to: {}", tx.to);
    println!("  amount: {}", tx.amount);
    println!("  nonce: {}", tx.nonce);
    println!("  coin: {}", account.coin);
    
    let payload = tx.to_bytes()
        .expect("failed to serialize transaction");
    
    println!("\npayload (hex): {}", hex::encode(&payload));
    
    let coin_type = match account.coin.as_str() {
        "ethereum" => CoinType::Ethereum,
        "solana" => CoinType::Solana,
        _ => {
            eprintln!("error: unknown coin type");
            std::process::exit(1);
        }
    };
    
    let signature = sign_payload(&account.private_key, coin_type, &payload)
        .expect("failed to sign transaction");
    
    println!("\nsignature (hex):");
    println!("  {}", signature);
}

fn handle_restore(
    mnemonic: Option<String>,
    count: Option<u32>,
    coin: Option<Vec<String>>,
    output_path: Option<std::path::PathBuf>,
) {
    println!("wallet restoration\n");
    
    let mnemonic_phrase = if let Some(m) = mnemonic {
        m
    } else {
        Input::<String>::new()
            .with_prompt("enter your 12 or 24 word mnemonic phrase")
            .interact()
            .expect("failed to get mnemonic")
    };
    
    let coins = if let Some(coin_list) = coin {
        parse_coin_types(&coin_list)
    } else {
        let coin_options = vec!["ethereum", "solana"];
        let selected = MultiSelect::new()
            .with_prompt("select coin types to restore")
            .items(&coin_options)
            .interact()
            .expect("failed to get coin selection");
        
        if selected.is_empty() {
            eprintln!("error: at least one coin type must be selected");
            std::process::exit(1);
        }
        
        selected.iter()
            .map(|&idx| match idx {
                0 => CoinType::Ethereum,
                1 => CoinType::Solana,
                _ => unreachable!(),
            })
            .collect()
    };
    
    let account_count = if let Some(c) = count {
        c
    } else {
        Input::<u32>::new()
            .with_prompt("how many accounts per coin type?")
            .default(1)
            .interact()
            .expect("failed to get account count")
    };
    
    let passphrase = if count.is_none() {
        let pass = Password::new()
            .with_prompt("passphrase (optional, press enter to skip)")
            .allow_empty_password(true)
            .interact()
            .expect("failed to get passphrase");
        
        if pass.is_empty() {
            None
        } else {
            Some(pass)
        }
    } else {
        None
    };
    
    println!("\nrestoring wallet...");
    let wallet = restore_wallet(
        &mnemonic_phrase,
        passphrase.as_deref(),
        account_count,
        coins,
    ).expect("failed to restore wallet");
    
    println!("wallet restored successfully!\n");
    
    println!("restored {} accounts:\n", wallet.accounts.len());
    for account in &wallet.accounts {
        println!("  {} [{}]:", account.coin, account.index);
        println!("    address: {}", account.public_address);
        println!();
    }
    
    if let Some(path) = output_path {
        save_wallet(&wallet, &path)
            .expect("failed to save wallet");
        println!("wallet saved to: {}", path.display());
        println!("file permissions set to 0o600 (owner read/write only)");
    } else {
        println!("wallet not saved. use --output-path to save.");
    }
}

fn parse_coin_types(coin_list: &[String]) -> Vec<CoinType> {
    coin_list.iter()
        .filter_map(|s| match s.to_lowercase().as_str() {
            "eth" | "ethereum" => Some(CoinType::Ethereum),
            "sol" | "solana" => Some(CoinType::Solana),
            _ => {
                eprintln!("Warning: Unknown coin type '{}'", s);
                None
            }
        })
        .collect()
}

fn save_wallet(wallet: &WalletOutput, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(wallet)?;
    
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    
    let mut permissions = file.metadata()?.permissions();
    permissions.set_mode(0o600);
    file.set_permissions(permissions)?;
    
    file.write_all(json.as_bytes())?;
    file.flush()?;
    
    Ok(())
}

fn load_wallet(path: &Path) -> Result<WalletOutput, Box<dyn std::error::Error>> {
    let json = std::fs::read_to_string(path)?;
    let wallet: WalletOutput = serde_json::from_str(&json)?;
    Ok(wallet)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    
    #[test]
    fn test_file_permissions() {
        let wallet = generate_wallet(1, vec![CoinType::Ethereum])
            .expect("failed to generate test wallet");
        
        let tmp_path = std::env::temp_dir().join("test_wallet_permissions.json");
        save_wallet(&wallet, &tmp_path)
            .expect("failed to save wallet");
        
        let metadata = fs::metadata(&tmp_path)
            .expect("failed to get file metadata");
        let permissions = metadata.permissions();
        
        let mode = permissions.mode() & 0o777;
        assert_eq!(mode, 0o600, "file permissions should be 0o600, got 0o{:o}", mode);
        
        fs::remove_file(&tmp_path).ok();
    }
}
