use crate::derive::Wallet;

fn export_key(wallet: &Wallet, export_hot: bool) -> String {
    if export_hot {
        wallet.mnemonic.to_string()
    } else {
        hex::encode(wallet.master_public_key.to_bytes())
    }
}

pub fn run_exports(
    wallet: &Wallet,
    exports: &[String],
    export_hot: bool,
    label: &str,
) -> Result<(), String> {
    let mut errors = Vec::new();
    for export in exports {
        let result = match export.as_str() {
            "sage" => sage::export_sage(wallet, export_hot, label),
            "chia" => chia::export_chia(wallet, export_hot, label),
            _ => Err("Unsupported wallet.".into()),
        };
        if let Err(e) = result {
            errors.push(format!("Export to {export} failed: {e}"));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

mod chia;
mod sage;
