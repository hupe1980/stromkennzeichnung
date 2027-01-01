//! What the release chain must keep: actions pinned by commit, committed lock files, no stored token.

const WORKFLOWS: [(&str, &str); 4] = [
    ("ci.yml", include_str!("../.github/workflows/ci.yml")),
    ("pages.yml", include_str!("../.github/workflows/pages.yml")),
    ("python.yml", include_str!("../.github/workflows/python.yml")),
    ("release.yml", include_str!("../.github/workflows/release.yml")),
];

#[test]
fn every_workflow_is_checked() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/workflows");
    assert_eq!(std::fs::read_dir(directory).unwrap().count(), WORKFLOWS.len());
}

#[test]
fn every_action_is_pinned_by_commit() {
    for (name, workflow) in WORKFLOWS {
        for line in workflow.lines() {
            let Some(action) = line.trim_start_matches([' ', '-']).strip_prefix("uses: ") else { continue };
            if action.starts_with("./.github/workflows/") {
                continue;
            }
            let (_, version) = action.split_once('@').expect(action);
            let (commit, comment) = version.split_once(" # v").expect(action);
            assert!(commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit()), "{name}: {action}");
            assert!(!comment.is_empty());
        }
    }
}

#[test]
fn builds_use_the_lock_files() {
    for (name, workflow) in WORKFLOWS {
        for line in workflow.lines().map(str::trim) {
            let builds = [
                "cargo test",
                "cargo build",
                "cargo clippy",
                "cargo doc",
                "cargo run",
                "cargo package",
                "cargo publish",
                "args: --release",
            ];
            if builds.iter().any(|command| line.contains(command)) {
                assert!(line.contains("--locked"), "{name}: {line}");
            }
        }
    }
    assert!(!include_str!("../Cargo.lock").is_empty() && !include_str!("../python/Cargo.lock").is_empty());
}

#[test]
fn publishing_uses_the_trusted_publishers_and_no_stored_token() {
    for (name, workflow) in WORKFLOWS {
        assert!(!workflow.contains("secrets."), "{name}");
        assert!(workflow.contains("\npermissions:\n  contents: read\n"), "{name}");
    }
    let release = WORKFLOWS[3].1;
    assert!(release.contains("environment: crates-io\n") && release.contains("environment: pypi\n"));
    assert_eq!(release.matches("id-token: write").count(), 2);
    let publish = release.find("cargo publish").unwrap();
    for check in ["Pre-releases are not supported", "CHANGELOG.md has no date"] {
        assert!(release.find(check).unwrap() < publish);
    }
}

#[test]
fn a_release_has_a_bill_of_materials_tried_before_it_is_published() {
    let (python, release) = (WORKFLOWS[2].1, WORKFLOWS[3].1);
    assert!(python.contains(".github/bom.py") && release.contains(".github/bom.py"));
    assert!(release.contains("needs: [publish, python]") && release.contains(".cdx.json"));
}

#[test]
fn both_dependency_trees_are_audited() {
    let ci = WORKFLOWS[0].1;
    assert_eq!(ci.matches("EmbarkStudios/cargo-deny-action@").count(), 2);
    assert!(ci.contains("manifest-path: python/Cargo.toml"));
}
