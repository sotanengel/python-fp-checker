use crate::model::{RuleId, Severity};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
}

impl Default for OutputFormat {
    fn default() -> Self {
        Self::Text
    }
}

impl FromStr for OutputFormat {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "text" => Ok(Self::Text),
            "json" => Ok(Self::Json),
            _ => Err(format!("unsupported output format: {value}")),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CheckerConfig {
    pub format: OutputFormat,
    pub fail_on: Severity,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub enabled_rules: Option<BTreeSet<RuleId>>,
    pub ignore_decorator_name: String,
}

impl Default for CheckerConfig {
    fn default() -> Self {
        Self {
            format: OutputFormat::Text,
            fail_on: Severity::Warning,
            include: Vec::new(),
            exclude: vec![
                "**/.git/**".to_owned(),
                "**/.venv/**".to_owned(),
                "**/__pycache__/**".to_owned(),
                "**/.mypy_cache/**".to_owned(),
                "**/.pytest_cache/**".to_owned(),
            ],
            enabled_rules: None,
            ignore_decorator_name: "fp_ignore".to_owned(),
        }
    }
}

impl CheckerConfig {
    #[must_use]
    pub fn is_rule_enabled(&self, rule_id: RuleId) -> bool {
        self.enabled_rules
            .as_ref()
            .map_or(true, |enabled_rules| enabled_rules.contains(&rule_id))
    }

    /// 部分設定を現在の設定へマージします。
    ///
    /// # Errors
    ///
    /// ルール ID、出力形式、重大度が不正な場合に返します。
    pub fn merge(&self, other: PartialCheckerConfig) -> Result<Self, ConfigError> {
        let enabled_rules = match other.rules {
            Some(rule_names) => {
                let mut parsed = BTreeSet::new();
                for rule_name in rule_names {
                    parsed.insert(RuleId::from_str(&rule_name).map_err(ConfigError::InvalidRule)?);
                }
                Some(parsed)
            }
            None => self.enabled_rules.clone(),
        };

        Ok(Self {
            format: other
                .format
                .map(|value| OutputFormat::from_str(&value))
                .transpose()
                .map_err(ConfigError::InvalidFormat)?
                .unwrap_or(self.format),
            fail_on: other
                .fail_on
                .map(|value| Severity::from_str(&value))
                .transpose()
                .map_err(ConfigError::InvalidSeverity)?
                .unwrap_or(self.fail_on),
            include: other.include.unwrap_or_else(|| self.include.clone()),
            exclude: other.exclude.unwrap_or_else(|| self.exclude.clone()),
            enabled_rules,
            ignore_decorator_name: other
                .ignore_decorator_name
                .unwrap_or_else(|| self.ignore_decorator_name.clone()),
        })
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to read config file: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse config file: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("{0}")]
    InvalidRule(String),
    #[error("{0}")]
    InvalidFormat(String),
    #[error("{0}")]
    InvalidSeverity(String),
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PartialCheckerConfig {
    pub format: Option<String>,
    pub fail_on: Option<String>,
    pub include: Option<Vec<String>>,
    pub exclude: Option<Vec<String>>,
    pub rules: Option<Vec<String>>,
    pub ignore_decorator_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PyProjectFile {
    tool: Option<PyProjectTool>,
}

#[derive(Debug, Deserialize)]
struct PyProjectTool {
    fp_checker: Option<PartialCheckerConfig>,
    #[serde(rename = "fp-checker")]
    fp_checker_dash: Option<PartialCheckerConfig>,
}

#[derive(Debug, Deserialize)]
struct DedicatedConfigFile {
    fp_checker: Option<PartialCheckerConfig>,
    #[serde(rename = "fp-checker")]
    fp_checker_dash: Option<PartialCheckerConfig>,
}

/// 設定ファイルを読み込み、`CheckerConfig` へ変換します。
///
/// # Errors
///
/// ファイルの読み込みまたは TOML の解釈に失敗した場合に返します。
pub fn load_config_from_path(path: impl AsRef<Path>) -> Result<CheckerConfig, ConfigError> {
    let path = path.as_ref();
    let content = fs::read_to_string(path)?;
    let partial = if path.file_name().and_then(|name| name.to_str()) == Some("pyproject.toml") {
        let file: PyProjectFile = toml::from_str(&content)?;
        file.tool
            .and_then(|tool| tool.fp_checker.or(tool.fp_checker_dash))
            .unwrap_or_default()
    } else if let Ok(config) = toml::from_str::<PartialCheckerConfig>(&content) {
        config
    } else {
        let file: DedicatedConfigFile = toml::from_str(&content)?;
        file.fp_checker.or(file.fp_checker_dash).unwrap_or_default()
    };

    CheckerConfig::default().merge(partial)
}

pub fn discover_config(target: impl AsRef<Path>) -> Option<PathBuf> {
    let mut cursor = if target.as_ref().is_dir() {
        target.as_ref().to_path_buf()
    } else {
        target.as_ref().parent()?.to_path_buf()
    };

    loop {
        let pyproject = cursor.join("pyproject.toml");
        if pyproject.is_file() {
            return Some(pyproject);
        }

        let checker_toml = cursor.join(".fp-checker.toml");
        if checker_toml.is_file() {
            return Some(checker_toml);
        }

        if !cursor.pop() {
            return None;
        }
    }
}
