use assert_cmd::Command;
use predicates::prelude::predicate;
use std::path::PathBuf;

fn fixture_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(relative)
}

#[test]
fn cli_outputs_json_and_non_zero_exit_for_violations() {
    let mut command = Command::cargo_bin("fp-checker").unwrap();
    command
        .arg("check")
        .arg(fixture_path("sample_project"))
        .arg("--format")
        .arg("json");

    command
        .assert()
        .code(1)
        .stdout(predicate::str::contains("\"summary\""))
        .stdout(predicate::str::contains("mutable_global_state"));
}
