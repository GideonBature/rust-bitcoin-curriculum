use btclib::crypto::PrivateKey;
use wallet::Core;

#[test]
fn core_constructs_with_key() {
    let key = PrivateKey::generate().expect("keygen");
    let core = Core::new(key);
    let _ = core.balance_sats();
}

#[test]
fn send_builds_transaction() {
    let sk = PrivateKey::generate().unwrap();
    let pk = sk.public_key().unwrap();
    let core = Core::new(sk);
    let tx = core.send(&pk, 1);
    assert!(tx.is_ok(), "implement Core::send for Week 8");
}

#[test]
fn capstone_workspace_builds_all_bins() {
    let manifest = format!(
        "{}/../../../cohort-workspace/Cargo.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let status = std::process::Command::new("cargo")
        .args(["build", "--manifest-path", &manifest, "--release"])
        .status()
        .unwrap();
    assert!(status.success(), "all bins must build for capstone");
}
