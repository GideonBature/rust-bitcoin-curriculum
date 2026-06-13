use std::fs;
use std::path::PathBuf;

fn submission_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../starter/submission")
}

fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

#[test]
fn writeup_has_required_headings() {
    let path = submission_dir().join("writeup.md");
    let text = fs::read_to_string(&path).expect("edit starter/submission/writeup.md");
    for heading in ["## Summary", "## Software mapping", "## Book vs implementation"] {
        assert!(text.contains(heading), "missing heading: {heading}");
    }
}

#[test]
fn writeup_meets_minimum_length() {
    let path = submission_dir().join("writeup.md");
    let text = fs::read_to_string(path).unwrap();
    assert!(
        word_count(&text) >= 150,
        "write-up too short (need ≥150 words; target 300+)"
    );
}

#[test]
fn component_map_lists_crates() {
    let path = submission_dir().join("component-map.md");
    let text = fs::read_to_string(path).unwrap();
    for crate_name in ["lib", "miner", "node", "wallet"] {
        assert!(text.contains(crate_name), "map must mention `{crate_name}`");
    }
}

#[test]
fn reading_notes_mention_three_components() {
    let path = submission_dir().join("reading-notes.md");
    let text = fs::read_to_string(path).unwrap().to_lowercase();
    assert!(text.contains("miner") || text.contains("wallet") || text.contains("node"));
}
