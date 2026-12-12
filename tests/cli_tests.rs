//! Integration tests for CLI argument parsing, mnemonic input and exports.

use std::fs;
use std::io::Write;
use std::process::{Command, Output, Stdio};

const PHRASE: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

fn xch_keygen() -> Command {
    Command::new(env!("CARGO_BIN_EXE_xch-keygen"))
}

fn with_stdin(args: &[&str], input: &[u8]) -> Output {
    let mut child = xch_keygen()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn assert_input_error(output: Output) {
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("mnemonic"));
}

#[test]
fn cli_help_and_version() {
    let help = xch_keygen().arg("--help").output().unwrap();
    assert!(help.status.success());
    let stdout = String::from_utf8_lossy(&help.stdout);
    for flag in ["--words", "--addresses", "--show-phrase", "--export-hot"] {
        assert!(stdout.contains(flag));
    }
    let version = xch_keygen().arg("--version").output().unwrap();
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn cli_generates_requested_word_count_without_input() {
    for (args, count) in [(&[][..], 24), (&["-w", "12"], 12), (&["-w", "24"], 24)] {
        let output = xch_keygen().args(args).args(["-a", "0"]).output().unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        let phrase = stdout
            .lines()
            .find_map(|s| s.strip_prefix("Mnemonic: "))
            .unwrap();
        assert_eq!(phrase.split_whitespace().count(), count);
        assert!(bip39::Mnemonic::parse(phrase).is_ok());
    }
}

#[test]
fn cli_rejects_invalid_options() {
    for args in [
        &["-w", "18"][..],
        &["-r", "-s", "1"],
        &["-m", "100"],
        &["--show-phrase"],
        &["-p", "file"],
        &["-e"],
        &["-e", "--export-hot"],
        &["--export-hot"],
    ] {
        let output = xch_keygen().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn cli_mnemonic_from_known_phrase() {
    let input = format!("  {}  \r\n", PHRASE.to_uppercase());
    let output = with_stdin(&["-a", "1", "--enable-naming"], input.as_bytes());
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Label: idle-rare-employ"));
    assert!(stdout.contains("Fingerprint: 3781984839"));
    assert!(stdout.contains(&format!("Mnemonic: {PHRASE}")));
    assert!(stdout.contains("Master Public Key: 82ae65efe846b15a92c51b7ad6c32589fd79d38263d3cbefbeeba08be8e90d8bc335a1e2fcc66a10b8c817c06232285a"));
    assert!(
        stdout
            .contains("Hardened    xch17m20cjztjwevl3rtql5j02rc0mgvmtup24lpq8esctctkaj3g54szqxuju")
    );
    assert!(
        stdout
            .contains("Unhardened  xch10y5nzscm52tkudhr40qtxhypr9y9x670wlee4rveas4pttcwsj7q7psn9w")
    );
}

#[test]
fn cli_prompt_requires_a_phrase_even_with_redirected_input() {
    for args in [&["-p", "-q"][..], &["-p", "--show-phrase", "-q"]] {
        assert_input_error(with_stdin(args, b""));
        assert_input_error(with_stdin(args, b"  \n"));
        let output = with_stdin(args, PHRASE.as_bytes());
        assert!(output.status.success());
        assert!(output.stdout.is_empty());
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn cli_rejects_invalid_stdin() {
    assert_input_error(with_stdin(&[], b"not a mnemonic\n"));
    assert_input_error(with_stdin(&[], b"\xff\n"));
}

#[test]
fn cli_explicit_file_never_falls_back_to_generation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("phrase");
    let run = || xch_keygen().arg(&path).output().unwrap();
    assert_input_error(run());
    for contents in [&b""[..], b" \n", b"\xff", b"invalid"] {
        fs::write(&path, contents).unwrap();
        assert_input_error(run());
    }
    fs::write(&path, PHRASE).unwrap();
    let output = run();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Fingerprint: 3781984839"));
}

#[test]
fn cli_quiet_generation_without_export() {
    let output = xch_keygen().arg("-q").output().unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn cli_quiet_generation_rejects_only_public_exports() {
    let dir = tempfile::tempdir().unwrap();
    let mut cmd = xch_keygen();
    cmd.env("SAGE_RPC_CERT_PATH", dir.path().join("missing.crt"))
        .env("SAGE_RPC_HOST", "127.0.0.1:0")
        .args(["-q", "-e", "sage"]);
    assert_input_error(cmd.output().unwrap());

    let output = cmd.arg("--export-hot").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Export to sage failed"));
}

#[test]
fn cli_quiet_existing_phrase_reports_sage_import_failure() {
    let dir = tempfile::tempdir().unwrap();
    let phrase = dir.path().join("phrase");
    let cert = dir.path().join("wallet.crt");
    let key = dir.path().join("wallet.key");
    fs::write(&phrase, PHRASE).unwrap();
    // Valid credentials let client setup succeed. Port zero makes the import fail.
    let identity = chia::ssl::ChiaCertificate::generate().unwrap();
    fs::write(&cert, identity.cert_pem).unwrap();
    fs::write(&key, identity.key_pem).unwrap();
    let output = xch_keygen()
        .env("SAGE_RPC_CERT_PATH", cert)
        .env("SAGE_RPC_KEY_PATH", key)
        .env("SAGE_RPC_HOST", "127.0.0.1:0")
        .env("NO_PROXY", "*")
        .arg(phrase)
        .args(["-q", "-e", "sage"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Export to sage failed"));
    assert!(!stderr.contains("set up Sage RPC client"));
    assert!(!stderr.contains(PHRASE));
}

#[cfg(unix)]
#[test]
fn cli_reports_each_failed_export() {
    let dir = tempfile::tempdir().unwrap();
    let output = xch_keygen()
        .env("HOME", dir.path())
        .env("SAGE_RPC_HOST", "127.0.0.1:0")
        .env("SAGE_RPC_CERT_PATH", dir.path().join("missing.crt"))
        .args(["-q", "-e", "sage", "chia", "--export-hot"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Export to sage failed"));
    assert!(stderr.contains("Export to chia failed"));
    assert!(stderr.contains("private_daemon.crt"));
}

#[test]
fn cli_sage_limit_error_retains_non_quiet_wallet_output() {
    let output = xch_keygen()
        .env("SAGE_RPC_HOST", "127.0.0.1:0")
        .args(["-o", "4294967295", "-a", "1", "-e", "sage"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Sage cannot include address index"));
    assert!(String::from_utf8_lossy(&output.stdout).contains("Mnemonic: "));
}
