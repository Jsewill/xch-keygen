//! Chia daemon export via SSL-protected websocket.
//!
//! This module loads SSL certificates, establishes TLS connections, and
//! constructs `add_key` RPC payloads.

use std::error::Error;

use crate::chia_rpc::daemon::add_key::Command;
use crate::chia_rpc::websocket::Request;
use crate::derive::Wallet;

mod ssl;
mod websocket;

pub fn build_add_key_command(wallet: &Wallet, export_hot: bool, label: &str) -> Command {
    Command {
        kc_service: None,
        kc_user: None,
        mnemonic_or_pk: super::export_key(wallet, export_hot),
        label: (!label.is_empty()).then(|| label.to_string()),
        private: Some(export_hot),
    }
}

pub fn build_websocket_request(cmd: Command) -> Request<Command> {
    Request {
        ack: false,
        command: "add_key".to_string(),
        request_id: Some(String::new()),
        origin: Some("xch-keygen".to_string()),
        destination: "daemon".to_string(),
        data: cmd,
    }
}

pub fn export_chia(wallet: &Wallet, export_hot: bool, label: &str) -> Result<(), Box<dyn Error>> {
    let cmd = build_add_key_command(wallet, export_hot, label);
    websocket::send_add_key(&build_websocket_request(cmd))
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
    fn add_key_sends_a_mnemonic_only_for_hot_exports() {
        let args = Args::parse_from(["xch-keygen"]);
        let mnemonic = Mnemonic::from_entropy(&[0; 16]).unwrap();
        let wallet = Wallet::new(&mnemonic, &args, &mut ChaCha20Rng::seed_from_u64(0)).unwrap();

        let public = build_add_key_command(&wallet, false, "");
        assert_eq!(public.private, Some(false));
        assert_eq!(
            public.mnemonic_or_pk,
            hex::encode(wallet.master_public_key.to_bytes())
        );
        assert!(public.label.is_none());

        let hot = build_add_key_command(&wallet, true, "test");
        assert_eq!(hot.private, Some(true));
        assert_eq!(hot.mnemonic_or_pk, mnemonic.to_string());
        assert_eq!(hot.label.as_deref(), Some("test"));
    }
}
