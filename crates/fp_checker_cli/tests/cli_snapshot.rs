use assert_cmd::Command;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture_path(relative: &str) -> PathBuf {
    workspace_root().join(relative)
}

#[test]
fn cli_json_output_matches_expected_snapshot() {
    let output = Command::cargo_bin("fp-checker")
        .unwrap()
        .current_dir(workspace_root())
        .arg("check")
        .arg("tests/fixtures/sample_project")
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));

    let actual: Value = serde_json::from_slice(&output.stdout).unwrap();
    let expected: Value = serde_json::from_str(
        &fs::read_to_string(fixture_path(
            "tests/fixtures/expected/sample_project_report.json",
        ))
        .unwrap(),
    )
    .unwrap();

    assert_eq!(actual, expected);
}

#[test]
fn cli_sarif_output_matches_expected_shape() {
    let output = Command::cargo_bin("fp-checker")
        .unwrap()
        .current_dir(workspace_root())
        .arg("check")
        .arg("tests/fixtures/sample_project")
        .arg("--format")
        .arg("sarif")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));

    let actual: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(actual.get("version").and_then(Value::as_str), Some("2.1.0"));
    assert!(actual.get("runs").and_then(Value::as_array).is_some());
    assert!(actual["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .is_some_and(|rules| !rules.is_empty()));
    assert!(actual["runs"][0]["results"]
        .as_array()
        .is_some_and(|results| !results.is_empty()));
}
