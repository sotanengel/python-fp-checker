use assert_cmd::Command;
use predicates::prelude::predicate;
use predicates::prelude::PredicateBooleanExt;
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

#[test]
fn cli_arguments_override_config_file_values() {
    let mut command = Command::cargo_bin("fp-checker").unwrap();
    command
        .arg("check")
        .arg(fixture_path("sample_project"))
        .arg("--config")
        .arg(fixture_path("sample_project/pyproject.toml"))
        .arg("--rule")
        .arg("direct_io");

    command
        .assert()
        .code(1)
        .stdout(predicate::str::contains("\"summary\""))
        .stdout(predicate::str::contains("direct_io"))
        .stdout(predicate::str::contains("mutable_global_state").not());
}

#[test]
fn cli_format_argument_overrides_config_file_value() {
    let mut command = Command::cargo_bin("fp-checker").unwrap();
    command
        .arg("check")
        .arg(fixture_path("standalone_config"))
        .arg("--config")
        .arg(fixture_path("standalone_config/.fp-checker.toml"))
        .arg("--format")
        .arg("json");

    command
        .assert()
        .code(0)
        .stdout(predicate::str::contains("\"summary\""))
        .stdout(predicate::str::contains("\"files\": 1"))
        .stdout(predicate::str::contains("fp-checker report").not());
}
