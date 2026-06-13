use std::fs;
use std::path::PathBuf;

fn submission_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../starter/submission")
}

fn words(path: &PathBuf) -> usize {
    fs::read_to_string(path)
        .unwrap_or_default()
        .split_whitespace()
        .count()
}

#[test]
fn architecture_has_required_sections() {
    let text = fs::read_to_string(submission_dir().join("architecture.md")).unwrap();
    for section in [
        "## System diagram",
        "## Transaction lifecycle",
        "## Limitations vs real Bitcoin",
    ] {
        assert!(text.contains(section), "missing {section}");
    }
}

#[test]
fn reflection_meets_word_count() {
    assert!(
        words(&submission_dir().join("reflection.md")) >= 200,
        "reflection needs ~500 words (minimum 200 for CI)"
    );
}

#[test]
fn demo_checklist_complete() {
    let text = fs::read_to_string(submission_dir().join("demo-checklist.md")).unwrap();
    assert!(text.contains("Demo video link"));
}
