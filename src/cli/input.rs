use bip39::Mnemonic;
use std::fs;
use std::io::{self, IsTerminal};

use crate::cli::Args;

pub fn read_mnemonic(args: &Args) -> Result<Option<Mnemonic>, String> {
    let input = if let Some(path) = &args.path {
        fs::read_to_string(path)
            .map_err(|e| format!("Couldn't read mnemonic from {}: {e}", path.display()))?
    } else if io::stdin().is_terminal() {
        if !args.phrase {
            return Ok(None);
        }
        eprint!("Enter mnemonic seed phrase: ");
        if args.show_phrase {
            read_line()?
        } else {
            rpassword::read_password().map_err(|e| format!("Couldn't read mnemonic: {e}"))?
        }
    } else {
        read_line()?
    };

    let trimmed = input.trim();
    if trimmed.is_empty() {
        if args.phrase || args.path.is_some() {
            return Err("Expected a mnemonic seed phrase, but the input was empty.".to_string());
        }
        return Ok(None);
    }

    Mnemonic::parse(trimmed.to_lowercase())
        .map(Some)
        .map_err(|e| format!("Couldn't parse mnemonic phrase: {e}"))
}

fn read_line() -> Result<String, String> {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|e| format!("Couldn't read mnemonic from stdin: {e}"))?;
    Ok(input)
}
