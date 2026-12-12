use sage_api::ImportKey;
use std::error::Error;

use crate::derive::Wallet;

fn build_import_key_request(
    wallet: &Wallet,
    export_hot: bool,
    label: &str,
) -> Result<ImportKey, Box<dyn Error>> {
    // Sage derives indices in 0..derivation_index.
    let derivation_index = match wallet.indices.last() {
        Some(last) => last
            .checked_add(1)
            .ok_or("Sage cannot include address index 4294967295.")?,
        None => 0,
    };
    Ok(ImportKey {
        name: label.to_string(),
        key: super::export_key(wallet, export_hot),
        derivation_index,
        hardened: Some(export_hot),
        unhardened: Some(true),
        emoji: Some(String::new()),
        save_secrets: true,
        login: false,
    })
}

pub fn export_sage(wallet: &Wallet, export_hot: bool, label: &str) -> Result<(), Box<dyn Error>> {
    let request = build_import_key_request(wallet, export_hot, label)?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let client =
        sage_client::Client::new().map_err(|e| format!("Couldn't set up Sage RPC client: {e}"))?;

    rt.block_on(client.import_key(request))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Args;
    use bip39::Mnemonic;
    use clap::Parser;
    use rand::SeedableRng;
    use rand_chacha::ChaCha20Rng;

    #[test]
    fn import_key_requests_hardened_derivation_only_for_hot_exports() {
        let args = Args::parse_from(["xch-keygen", "-o", "7", "-a", "3", "-s", "2"]);
        let mnemonic = Mnemonic::from_entropy(&[0; 16]).unwrap();
        let wallet = Wallet::new(&mnemonic, &args, &mut ChaCha20Rng::seed_from_u64(0)).unwrap();

        let public = build_import_key_request(&wallet, false, "").unwrap();
        assert_eq!(public.key, hex::encode(wallet.master_public_key.to_bytes()));
        assert_eq!(public.derivation_index, 14);
        assert_eq!(public.unhardened, Some(true));
        assert_eq!(public.hardened, Some(false));

        let hot = build_import_key_request(&wallet, true, "test").unwrap();
        assert_eq!(hot.key, mnemonic.to_string());
        assert_eq!(hot.name, "test");
        assert_eq!(hot.derivation_index, 14);
        assert_eq!(hot.unhardened, Some(true));
        assert_eq!(hot.hardened, Some(true));
    }
}
