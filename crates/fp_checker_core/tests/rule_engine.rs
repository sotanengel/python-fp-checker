use fp_checker_core::{check_code, CheckerConfig, RuleId};
use std::collections::BTreeSet;

fn run_rule(rule_id: RuleId, source: &str) -> Vec<fp_checker_core::Diagnostic> {
    let config = CheckerConfig {
        enabled_rules: Some(BTreeSet::from([rule_id])),
        ..CheckerConfig::default()
    };
    let report = check_code(source, "memory.py", &config);
    report
        .files
        .into_iter()
        .flat_map(|file| file.diagnostics)
        .filter(|diagnostic| diagnostic.rule_id == rule_id)
        .collect()
}

#[test]
fn mutable_global_state_rule_detects_reference() {
    let diagnostics = run_rule(
        RuleId::MutableGlobalState,
        "STATE = []\n\ndef f():\n    return STATE\n",
    );
    assert_eq!(diagnostics.len(), 1);
}

#[test]
fn assignment_overuse_rule_detects_multiple_assignments() {
    let diagnostics = run_rule(
        RuleId::AssignmentOveruse,
        "def f(value):\n    a = value\n    b = a\n    c = b\n    d = c\n    return d\n",
    );
    assert_eq!(diagnostics.len(), 1);
}

#[test]
fn direct_io_rule_detects_print_and_open() {
    let diagnostics = run_rule(
        RuleId::DirectIo,
        "def f(path):\n    print(path)\n    return open(path)\n",
    );
    assert_eq!(diagnostics.len(), 2);
}

#[test]
fn non_deterministic_rule_detects_random_and_time() {
    let diagnostics = run_rule(
        RuleId::NonDeterministicUse,
        "import random\nimport time\n\ndef f():\n    return random.random() + time.time()\n",
    );
    assert_eq!(diagnostics.len(), 2);
}

#[test]
fn external_state_side_effect_rule_detects_attribute_write() {
    let diagnostics = run_rule(
        RuleId::ExternalStateSideEffect,
        "def f(obj):\n    obj.value = 1\n    obj.save()\n    return obj\n",
    );
    assert!(diagnostics.len() >= 2);
}

#[test]
fn mutable_default_argument_rule_detects_mutable_defaults() {
    let diagnostics = run_rule(
        RuleId::MutableDefaultArgument,
        "def f(items=[], mapping={}):\n    return items, mapping\n",
    );
    assert_eq!(diagnostics.len(), 2);
}

#[test]
fn direct_effectful_call_rule_detects_logging() {
    let diagnostics = run_rule(
        RuleId::DirectEffectfulCall,
        "import logging\n\ndef f():\n    logging.info('hello')\n",
    );
    assert_eq!(diagnostics.len(), 1);
}

#[test]
fn global_nonlocal_rule_detects_global_and_nonlocal() {
    let diagnostics = run_rule(
        RuleId::GlobalNonlocalUsage,
        "STATE = 0\n\ndef outer():\n    value = 0\n    def inner():\n        nonlocal value\n        global STATE\n        STATE = value\n    return inner\n",
    );
    assert_eq!(diagnostics.len(), 2);
}
