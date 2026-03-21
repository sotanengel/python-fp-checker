use fp_checker_core::{
    check_path, discover_config, load_config_from_path, CheckerConfig, OutputFormat, RuleId,
};
use std::path::PathBuf;

fn fixture_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(relative)
}

#[test]
fn discover_config_finds_dedicated_config_file_from_nested_path() {
    let target = fixture_path("standalone_config/src/module/app.py");
    let discovered = discover_config(&target).unwrap();

    assert_eq!(
        discovered.file_name().and_then(|name| name.to_str()),
        Some(".fp-checker.toml")
    );
}

#[test]
fn dedicated_config_file_is_loaded_correctly() {
    let config = load_config_from_path(fixture_path("standalone_config/.fp-checker.toml")).unwrap();

    assert!(matches!(config.format, OutputFormat::Text));
    assert_eq!(config.ignore_decorator_name, "custom_ignore");
    assert!(config.is_rule_enabled(RuleId::DirectIo));
    assert!(!config.is_rule_enabled(RuleId::MutableGlobalState));
}

#[test]
fn merge_overrides_existing_values() {
    let base = CheckerConfig::default();
    let override_file =
        load_config_from_path(fixture_path("standalone_config/.fp-checker.toml")).unwrap();

    assert_ne!(
        base.ignore_decorator_name,
        override_file.ignore_decorator_name
    );
}

#[test]
fn config_loader_rejects_unknown_keys() {
    let error = load_config_from_path(fixture_path("invalid_config.toml")).unwrap_err();

    assert!(error.to_string().contains("unknown field `unknown_option`"));
}

#[test]
fn include_patterns_are_resolved_from_config_base_dir_for_directory_targets() {
    let config = load_config_from_path(fixture_path("standalone_config/.fp-checker.toml")).unwrap();
    let report = check_path(fixture_path("standalone_config"), &config).unwrap();

    assert_eq!(report.summary.files, 1);
    assert_eq!(report.summary.checked_functions, 1);
}

#[test]
fn include_patterns_are_resolved_from_config_base_dir_for_file_targets() {
    let config = load_config_from_path(fixture_path("standalone_config/.fp-checker.toml")).unwrap();
    let report = check_path(fixture_path("standalone_config/src/module/app.py"), &config).unwrap();

    assert_eq!(report.summary.files, 1);
    assert_eq!(report.summary.checked_functions, 1);
}
