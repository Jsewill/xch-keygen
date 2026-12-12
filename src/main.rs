// Copyright 2025 Abraham Sewill <abraham.sewill@proton.me>
// SPDX-License-Identifier: MIT

use clap::Parser;
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;

use xch_keygen::cli;
use xch_keygen::cli::Args;
use xch_keygen::derive;
use xch_keygen::export;
use xch_keygen::output;

#[cfg(unix)]
fn reset_sigpipe() {
    // Restore default SIGPIPE handling so `xch-keygen | head` exits cleanly
    // instead of panicking on a closed pipe. See rust-lang/rust#46016.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

#[cfg(not(unix))]
fn reset_sigpipe() {}

fn main() {
    reset_sigpipe();
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<(), String> {
    let mut rng = ChaCha20Rng::from_os_rng();

    let mnemonic = match cli::input::read_mnemonic(&args)? {
        Some(mnemonic) => mnemonic,
        None if args.quiet && !args.export.is_empty() && !args.export_hot => {
            return Err("A quiet public-key export requires an existing mnemonic. \
                        Supply one or omit --quiet to see the new recovery phrase."
                .to_string());
        }
        None => derive::generate_mnemonic(args.words.unwrap_or(24), &mut rng),
    };
    let wallet = derive::Wallet::new(&mnemonic, &args, &mut rng)?;

    let label = if args.enable_naming {
        derive::fingerprint_name(wallet.fingerprint)
    } else {
        String::new()
    };

    let result = export::run_exports(&wallet, &args.export, args.export_hot, &label);
    if !args.quiet {
        output::print_wallet(&wallet, &label);
    }
    result
}
