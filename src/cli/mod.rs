use clap::{Parser, builder::TypedValueParser};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[arg(value_name = "FILE", help = "Read an existing mnemonic from a file.")]
    pub path: Option<PathBuf>,
    #[arg(
        short,
        long,
        help = "Prompt for a mnemonic seed phrase with input hidden.",
        conflicts_with = "path"
    )]
    pub phrase: bool,
    #[arg(
        long,
        help = "Show the mnemonic as you type it at the prompt.",
        requires = "phrase"
    )]
    pub show_phrase: bool,
    #[arg(
        short,
        long,
        help = "Word count for a new mnemonic (default 24).",
        value_name = "num_words",
        value_parser = clap::builder::PossibleValuesParser::new(["12", "24"]).map(|s| s.parse::<u8>().unwrap())
    )]
    pub words: Option<u8>,
    #[arg(
        short,
        long,
        help = "Number of addresses of each type to generate (default 10).",
        value_name = "num_addresses"
    )]
    pub addresses: Option<u32>,
    #[arg(
        short,
        long,
        help = "First eligible address index (default 0).",
        value_name = "offset"
    )]
    pub offset: Option<u32>,
    #[arg(
        short,
        long,
        help = "Number of address indices to skip between derivations.",
        value_name = "skip",
        conflicts_with = "random"
    )]
    pub skip: Option<u32>,
    #[arg(
        short,
        long,
        help = "Sample distinct indices in sorted order. Set --max above offset + count for variation."
    )]
    pub random: bool,
    #[arg(
        short = 'm',
        long = "max",
        help = "Exclusive upper bound for random indices. The minimum and default are offset + count.",
        value_name = "max_height",
        requires = "random"
    )]
    pub height: Option<u32>,
    #[arg(
        short,
        long,
        help = "Don't print wallet details. Public-only exports then require an existing mnemonic."
    )]
    pub quiet: bool,
    #[arg(
        short,
        long,
        help = "Export the public key to one or more wallets.",
        value_name = "app_name",
        num_args = 1..,
        value_parser = ["sage", "chia"]
    )]
    pub export: Vec<String>,
    #[arg(
        long,
        help = "Send the mnemonic to each export destination.",
        requires = "export"
    )]
    pub export_hot: bool,
    #[arg(long, help = "Generate a wallet label from the fingerprint.")]
    pub enable_naming: bool,
}

pub mod input;
