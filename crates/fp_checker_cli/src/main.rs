use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use fp_checker_core::{
    check_path, discover_config, load_config_from_path, render_report, CheckerConfig, OutputFormat,
    RuleId, Severity,
};
use std::collections::BTreeSet;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "fp-checker")]
#[command(about = "Check Python code for functional-programming-oriented rule violations")]
#[command(
    after_help = "Examples:\n  fp-checker check src\n  fp-checker check src --format json\n  fp-checker check src --fail-on error\n  fp-checker check . --config .fp-checker.toml"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    #[command(
        after_help = "Examples:\n  fp-checker check src\n  fp-checker check src --format json\n  fp-checker check src --rule direct_io,non_deterministic_use\n  fp-checker check . --config .fp-checker.toml --rule no_eval"
    )]
    Check(CheckArgs),
}

#[derive(Debug, Args)]
struct CheckArgs {
    path: PathBuf,
    #[arg(long, value_parser = ["text", "json", "sarif"])]
    format: Option<String>,
    #[arg(long, value_delimiter = ',')]
    include: Vec<String>,
    #[arg(long, value_delimiter = ',')]
    exclude: Vec<String>,
    #[arg(long, value_parser = ["info", "warning", "error"])]
    fail_on: Option<String>,
    #[arg(long, value_delimiter = ',')]
    rule: Vec<String>,
    #[arg(long)]
    ignore_decorator_name: Option<String>,
    #[arg(long)]
    config: Option<PathBuf>,
}

fn main() {
    let exit_code = match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error:?}");
            2
        }
    };
    std::process::exit(exit_code);
}

fn run() -> Result<i32> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Check(args) => {
            let config = build_config(&args)?;
            let report = check_path(&args.path, &config)?;
            let output = render_report(&report, config.format)?;
            println!("{output}");
            Ok(i32::from(report.should_fail(config.fail_on)))
        }
    }
}

fn build_config(args: &CheckArgs) -> Result<CheckerConfig> {
    let config_path = args.config.clone().or_else(|| discover_config(&args.path));
    let mut config = if let Some(config_path) = config_path {
        load_config_from_path(&config_path)
            .with_context(|| format!("failed to load config from {}", config_path.display()))?
    } else {
        CheckerConfig::default()
    };

    if let Some(format) = &args.format {
        config.format = format.parse::<OutputFormat>().map_err(anyhow::Error::msg)?;
    }
    if !args.include.is_empty() {
        config.include.clone_from(&args.include);
    }
    if !args.exclude.is_empty() {
        config.exclude.clone_from(&args.exclude);
    }
    if let Some(fail_on) = &args.fail_on {
        config.fail_on = fail_on.parse::<Severity>().map_err(anyhow::Error::msg)?;
    }
    if !args.rule.is_empty() {
        config.enabled_rules = Some(
            args.rule
                .iter()
                .map(|rule| rule.parse::<RuleId>().map_err(anyhow::Error::msg))
                .collect::<Result<BTreeSet<_>>>()?,
        );
    }
    if let Some(ignore_decorator_name) = &args.ignore_decorator_name {
        config
            .ignore_decorator_name
            .clone_from(ignore_decorator_name);
    }

    config.validate().map_err(anyhow::Error::msg)?;

    Ok(config)
}
