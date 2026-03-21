use crate::config::OutputFormat;
use crate::model::{Diagnostic, Severity};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct FileReport {
    pub path: String,
    pub checked_functions: usize,
    pub ignored_functions: usize,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Summary {
    pub files: usize,
    pub checked_functions: usize,
    pub ignored_functions: usize,
    pub diagnostics: usize,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Report {
    pub summary: Summary,
    pub files: Vec<FileReport>,
}

impl Report {
    #[must_use]
    pub fn should_fail(&self, fail_on: Severity) -> bool {
        self.files.iter().any(|file| {
            file.diagnostics
                .iter()
                .any(|diagnostic| diagnostic.severity >= fail_on)
        })
    }
}

/// レポートを text または JSON へ整形します。
///
/// # Errors
///
/// JSON 生成時にシリアライズへ失敗した場合に返します。
pub fn render_report(report: &Report, format: OutputFormat) -> Result<String, serde_json::Error> {
    match format {
        OutputFormat::Json => serde_json::to_string_pretty(report),
        OutputFormat::Text => Ok(render_text(report)),
    }
}

fn render_text(report: &Report) -> String {
    let mut lines = Vec::new();
    lines.push("fp-checker report".to_owned());
    lines.push(format!(
        "files={} checked_functions={} ignored_functions={} diagnostics={}",
        report.summary.files,
        report.summary.checked_functions,
        report.summary.ignored_functions,
        report.summary.diagnostics
    ));

    for file in &report.files {
        lines.push(String::new());
        lines.push(format!(
            "{} (checked={}, ignored={}, diagnostics={})",
            file.path,
            file.checked_functions,
            file.ignored_functions,
            file.diagnostics.len()
        ));
        for diagnostic in &file.diagnostics {
            lines.push(format!(
                "  [{}] {}:{}:{} {} ({})",
                diagnostic.severity,
                diagnostic.path,
                diagnostic.location.start.line,
                diagnostic.location.start.column,
                diagnostic.message,
                diagnostic.rule_id
            ));
            if let Some(function) = &diagnostic.function {
                lines.push(format!("    function: {function}"));
            }
            if let Some(hint) = &diagnostic.hint {
                lines.push(format!("    hint: {hint}"));
            }
        }
    }

    lines.join("\n")
}
