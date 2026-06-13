use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../cohort-workspace")
}

#[test]
fn workspace_has_four_members() {
    let root = workspace_root();
    for member in ["lib", "miner", "node", "wallet"] {
        assert!(
            root.join(member).join("Cargo.toml").is_file(),
            "missing crate: {member}"
        );
    }
}

#[test]
fn workspace_cargo_check_succeeds() {
    let manifest = workspace_root().join("Cargo.toml");
    let status = std::process::Command::new("cargo")
        .args(["check", "--manifest-path"])
        .arg(manifest)
        .status()
        .unwrap();
    assert!(status.success());
}
