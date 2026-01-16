use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "cold-cli")]
#[command(about = "a secure cold wallet cli for ethereum and solana", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    Generate {
        #[arg(short, long)]
        count: Option<u32>,
        
        #[arg(long, value_delimiter = ',')]
        coin: Option<Vec<String>>,
        
        #[arg(short, long)]
        output_path: Option<PathBuf>,
        
        #[arg(short, long)]
        json: bool,
    },
    
    Sign {
        #[arg(short, long)]
        wallet_path: PathBuf,
        
        #[arg(short, long)]
        to: String,
        
        #[arg(short, long)]
        amount: u64,
    },
    
    Restore {
        #[arg(short, long)]
        mnemonic: Option<String>,
        
        #[arg(short, long)]
        count: Option<u32>,
        
        #[arg(long, value_delimiter = ',')]
        coin: Option<Vec<String>>,
        
        #[arg(short, long)]
        output_path: Option<PathBuf>,
    },
}
