use setup_check::{cargo_version, rustc_version};

#[test]
fn rustc_is_installed() {
    let v = rustc_version().expect("install Rust via https://rustup.rs");
    assert!(v.starts_with("rustc"));
}

#[test]
fn cargo_is_installed() {
    let v = cargo_version().expect("cargo should ship with rustup");
    assert!(v.starts_with("cargo"));
}

#[test]
fn cohort_workspace_builds() {
    let status = std::process::Command::new("cargo")
        .args(["check", "--manifest-path"])
        .arg(workspace_manifest())
        .status()
        .expect("failed to run cargo");
    assert!(status.success(), "run: cd exercises/cohort-workspace && cargo check");
}

fn workspace_manifest() -> String {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .join("../../../../cohort-workspace/Cargo.toml")
        .to_string_lossy()
        .into_owned()
}
