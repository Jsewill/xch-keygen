use sage_api::ImportKey;
use std::error::Error;

use crate::derive::Wallet;

pub fn export_sage(wallet: &Wallet, export_hot: bool, label: &str) -> Result<(), Box<dyn Error>> {
    // Sage derives indices in 0..derivation_index.
    let derivation_index = match wallet.indices.last() {
        Some(last) => last
            .checked_add(1)
            .ok_or("Sage cannot include address index 4294967295.")?,
        None => 0,
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let client =
        sage_client::Client::new().map_err(|e| format!("Couldn't set up Sage RPC client: {e}"))?;
    let request = ImportKey {
        name: label.to_string(),
        key: super::export_key(wallet, export_hot),
        derivation_index,
        emoji: Some(String::new()),
        save_secrets: true,
        login: false,
    };

    rt.block_on(client.import_key(request))?;
    Ok(())
}
