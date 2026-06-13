use std::fs;
use std::path::PathBuf;

fn submission_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../starter/submission")
}

#[test]
fn cargo_log_exists_and_documents_check() {
    let path = submission_dir().join("cargo-log.md");
    let text = fs::read_to_string(&path).expect("fill in starter/submission/cargo-log.md");

    assert!(text.contains("cargo check"));
    assert!(
        !text.contains("(paste output here"),
        "replace placeholders in cargo-log.md with your terminal output"
    );
}

#[test]
fn cargo_log_includes_short_answers() {
    let text = fs::read_to_string(submission_dir().join("cargo-log.md")).unwrap();
    assert!(
        text.contains("What does `cargo check`"),
        "complete the short-answer section in cargo-log.md"
    );
}
