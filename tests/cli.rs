use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "pqc-ledger-test-{}-{unique}-{id}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn cli_produces_report_and_skips_unsafe_or_unscannable_inputs() {
    let fixture = Fixture::new();
    fs::write(
        fixture.0.join("app.py"),
        "rsa.generate_private_key( # <tag>\n",
    )
    .unwrap();
    fs::write(fixture.0.join("large.py"), vec![b'x'; 1024 * 1024 + 1]).unwrap();
    fs::write(fixture.0.join("binary.py"), [0xff]).unwrap();
    fs::create_dir(fixture.0.join("node_modules")).unwrap();
    fs::write(fixture.0.join("node_modules/hidden.js"), "createECDH('x')").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(fixture.0.join("app.py"), fixture.0.join("link.py")).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_pqc-ledger"))
        .arg("scan")
        .arg(&fixture.0)
        .args(["--format", "html"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let html = String::from_utf8(output.stdout).unwrap();
    assert!(html.contains("<strong>1</strong><span>review leads</span>"));
    assert!(html.contains("<strong>1</strong><span>source files scanned</span>"));
    assert!(html.contains("<strong>1</strong><span>directories skipped</span>"));
    #[cfg(unix)]
    assert!(html.contains("<strong>3</strong><span>files skipped</span>"));
    assert!(html.contains("app.py:1"));
    assert!(html.contains("&lt;tag&gt;"));
    assert!(!html.contains("hidden.js"));
}

#[test]
fn cli_rejects_missing_directory_and_unsupported_format() {
    let fixture = Fixture::new();
    let missing = Command::new(env!("CARGO_BIN_EXE_pqc-ledger"))
        .arg("scan")
        .arg(fixture.0.join("missing"))
        .output()
        .unwrap();
    assert!(!missing.status.success());
    assert!(missing.stdout.is_empty());
    let wrong_format = Command::new(env!("CARGO_BIN_EXE_pqc-ledger"))
        .arg("scan")
        .arg(&fixture.0)
        .args(["--format", "json"])
        .output()
        .unwrap();
    assert!(!wrong_format.status.success());
    assert!(wrong_format.stdout.is_empty());
}

#[test]
fn cli_finds_python_ed25519_and_x25519_key_generation() {
    let fixture = Fixture::new();
    fs::write(
        fixture.0.join("keys.py"),
        "signing_key = Ed25519PrivateKey.generate()\n\
         exchange_key = x25519.X25519PrivateKey.generate()\n\
         public_key = ed25519.Ed25519PublicKey.from_public_bytes(data)\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_pqc-ledger"))
        .arg("scan")
        .arg(&fixture.0)
        .output()
        .unwrap();
    assert!(output.status.success());
    let html = String::from_utf8(output.stdout).unwrap();
    assert!(html.contains("<strong>2</strong><span>review leads</span>"));
    assert!(html.contains("<h3>Ed25519</h3>"));
    assert!(html.contains("keys.py:1"));
    assert!(html.contains("<h3>X25519</h3>"));
    assert!(html.contains("keys.py:2"));
    assert!(!html.contains("keys.py:3"));
}

#[test]
fn cli_produces_ethereum_assessment_json() {
    let output = Command::new(env!("CARGO_BIN_EXE_pqc-ledger"))
        .args(["assess", "ethereum", "--format", "json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let json = String::from_utf8(output.stdout).unwrap();
    assert!(json.contains("\"network\": \"ethereum\""));
    assert!(json.contains("\"account-signatures\""));
    assert!(json.contains("\"validator-signatures\""));
    assert!(json.contains("\"blob-commitments\""));
    assert!(json.contains("\"candidate_approaches\""));
    assert!(json.contains("\"omitted_areas\""));
    assert!(json.contains("Offline ecosystem snapshot"));
}

#[test]
fn cli_rejects_unsupported_assessment_profile_and_format() {
    let unsupported = Command::new(env!("CARGO_BIN_EXE_pqc-ledger"))
        .args(["assess", "solana", "--format", "json"])
        .output()
        .unwrap();
    assert!(!unsupported.status.success());
    assert!(unsupported.stdout.is_empty());
    let wrong_format = Command::new(env!("CARGO_BIN_EXE_pqc-ledger"))
        .args(["assess", "ethereum", "--format", "html"])
        .output()
        .unwrap();
    assert!(!wrong_format.status.success());
    assert!(wrong_format.stdout.is_empty());
}
