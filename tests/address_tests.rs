//! Tests for address generation, encoding and output formatting.

use std::collections::HashSet;
use std::process::Command;

use chia::protocol::Bytes32;
use xch_keygen::output::encode_address;

fn xch_keygen() -> Command {
    Command::new(env!("CARGO_BIN_EXE_xch-keygen"))
}

/// Check both address tables and return their shared sequence of indices.
fn address_indices(args: &[&str]) -> Vec<u32> {
    let output = xch_keygen().args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let (_, table) = stdout.split_once("\nID ").expect("missing address table");
    let mut hardened = Vec::new();
    let mut unhardened = Vec::new();
    let mut addresses = HashSet::new();

    for line in table.lines().skip(1) {
        let mut fields = line.split_whitespace();
        let index = fields.next().unwrap().parse::<u32>().unwrap();
        match fields.next().unwrap() {
            "Hardened" => hardened.push(index),
            "Unhardened" => unhardened.push(index),
            kind => panic!("unexpected address type {kind}"),
        }
        let address = fields.next().unwrap();
        assert!(addresses.insert(address), "duplicate address");
        let (hrp, hash) = bech32::decode(address).unwrap();
        assert_eq!(hrp.as_str(), "xch");
        assert_eq!(hash.len(), 32);
        assert_eq!(hex::decode(fields.next().unwrap()).unwrap().len(), 48);
        assert!(fields.next().is_none());
    }
    assert_eq!(hardened, unhardened);
    hardened
}

#[test]
fn default_and_stepped_indices() {
    assert_eq!(address_indices(&[]), (0..10).collect::<Vec<_>>());
    assert_eq!(
        address_indices(&["-a", "3", "-s", "2", "-o", "7"]),
        [7, 10, 13]
    );
    assert!(address_indices(&["-a", "0"]).is_empty());
}

#[test]
fn random_indices_are_sorted_unique_and_in_range() {
    for max in ["1000", "4294967295"] {
        let indices = address_indices(&["-a", "3", "-o", "379", "-r", "-m", max]);
        assert_eq!(indices.len(), 3);
        assert!(indices.windows(2).all(|w| w[0] < w[1]));
        assert!(indices[0] >= 379 && indices[2] < max.parse::<u32>().unwrap());
    }
}

#[test]
fn random_without_a_wider_range_uses_all_indices() {
    let expected = [37, 38, 39];
    assert_eq!(address_indices(&["-a", "3", "-o", "37", "-r"]), expected);
    for max in ["10", "39", "40"] {
        assert_eq!(
            address_indices(&["-a", "3", "-o", "37", "-r", "-m", max]),
            expected
        );
    }
}

#[test]
fn last_index_can_reach_u32_max() {
    assert_eq!(
        address_indices(&["-o", "4294967295", "-a", "1"]),
        [u32::MAX]
    );
    assert_eq!(
        address_indices(&["-o", "4294967295", "-a", "1", "-r"]),
        [u32::MAX]
    );
    assert_eq!(
        address_indices(&["-o", "4294967293", "-a", "2", "-s", "1"]),
        [u32::MAX - 2, u32::MAX]
    );
    assert_eq!(address_indices(&["-a", "1", "-s", "4294967295"]), [0]);
}

#[test]
fn out_of_range_indices_fail_before_wallet_output() {
    for args in [
        &["-o", "4294967295", "-a", "2"][..],
        &["-o", "4294967295", "-a", "2", "-r"],
        &["-o", "4294967294", "-a", "2", "-s", "1"],
        &["-a", "2", "-s", "4294967295"],
    ] {
        let output = xch_keygen().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Address index"));
    }
}

#[test]
fn burn_address_encoding() {
    let mut hash = [0; 32];
    hash[30..].copy_from_slice(&[0xde, 0xad]);
    assert_eq!(
        encode_address(Bytes32::from(hash)),
        "xch1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqm6ks6e8mvy"
    );
}
