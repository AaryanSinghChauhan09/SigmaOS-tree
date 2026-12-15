//! Integration tests for SigmaOS-tree.

use sigmaos_tree_lib as tree;
use std::fs;
use std::path::PathBuf;

fn tmpdir() -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "sig-tree-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&d).unwrap();
    d
}

fn fixture() -> PathBuf {
    let d = tmpdir();
    fs::create_dir_all(d.join("src/nested")).unwrap();
    fs::create_dir_all(d.join("docs")).unwrap();
    fs::write(d.join("README.md"), "hi").unwrap();
    fs::write(d.join("src/main.rs"), "fn main() {}").unwrap();
    fs::write(d.join("src/nested/deep.txt"), "x").unwrap();
    fs::write(d.join("docs/guide.txt"), "g").unwrap();
    fs::write(d.join(".hidden"), "h").unwrap();
    d
}

#[test]
fn renders_basic_tree() {
    let d = fixture();
    let out = tree::render_text(&d, &tree::TreeOptions::default()).unwrap();
    assert!(out.contains("README.md"));
    assert!(out.contains("src/"));
    assert!(out.contains("nested/"));
    assert!(out.contains("docs/"));
    assert!(out.contains("directories"));
    assert!(out.contains("files"));
    // hidden excluded by default
    assert!(!out.contains(".hidden"));
    // connector glyphs present
    assert!(out.contains("├──") || out.contains("└──"));
}

#[test]
fn all_flag_shows_hidden() {
    let d = fixture();
    let opts = tree::TreeOptions {
        all: true,
        ..Default::default()
    };
    let out = tree::render_text(&d, &opts).unwrap();
    assert!(out.contains(".hidden"));
}

#[test]
fn dirs_only() {
    let d = fixture();
    let opts = tree::TreeOptions {
        dirs_only: true,
        ..Default::default()
    };
    let out = tree::render_text(&d, &opts).unwrap();
    assert!(out.contains("src/"));
    assert!(out.contains("nested/"));
    assert!(out.contains("docs/"));
    assert!(!out.contains("README.md"));
    assert!(out.contains("3 directories, 0 files"));
}

#[test]
fn max_depth_limits_recursion() {
    let d = fixture();
    let opts = tree::TreeOptions {
        max_depth: Some(1),
        ..Default::default()
    };
    let out = tree::render_text(&d, &opts).unwrap();
    assert!(out.contains("src/"));
    assert!(!out.contains("deep.txt"));
    assert!(!out.contains("nested/"));
}

#[test]
fn exclude_pattern() {
    let d = fixture();
    let opts = tree::TreeOptions {
        exclude: Some("*.md".to_string()),
        ..Default::default()
    };
    let out = tree::render_text(&d, &opts).unwrap();
    assert!(!out.contains("README.md"));
    assert!(out.contains("main.rs"));
}

#[test]
fn include_pattern_keeps_matching_files() {
    let d = fixture();
    let opts = tree::TreeOptions {
        include: Some("*.txt".to_string()),
        ..Default::default()
    };
    let out = tree::render_text(&d, &opts).unwrap();
    assert!(out.contains("deep.txt"));
    assert!(out.contains("guide.txt"));
    assert!(!out.contains("main.rs"));
}

#[test]
fn full_path_prefix() {
    let d = fixture();
    let opts = tree::TreeOptions {
        full_path: true,
        ..Default::default()
    };
    let out = tree::render_text(&d, &opts).unwrap();
    assert!(out.contains(&d.display().to_string()));
    assert!(out.contains("src/main.rs"));
}

#[test]
fn counts_are_accurate() {
    let d = fixture();
    let r = tree::render(&d, &tree::TreeOptions::default()).unwrap();
    // dirs: src, src/nested, docs = 3 ; files: README, main.rs, deep.txt, guide.txt = 4
    assert_eq!(r.dir_count, 3);
    assert_eq!(r.file_count, 4);
}

#[test]
fn missing_path_errors() {
    let e = tree::render_text(
        Path::new("/nonexistent-sigmaos-tree-test"),
        &tree::TreeOptions::default(),
    )
    .unwrap_err();
    assert!(e.to_string().contains("no such file"));
}

use std::path::Path;
