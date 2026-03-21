# 品質とセキュリティ

## CI

`ci.yml` では以下を実行します。

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`
- `tests/fixtures/report.schema.json` に対する JSON report schema validation
- `maturin build`
- wheel を `pip install` した上で Python import smoke test
- Ubuntu 上で Python `3.12` から `3.14` の Python API smoke test
- `cargo bench -p fp_checker_core --no-run` で benchmark harness のコンパイル確認が可能

## セキュリティ

`security.yml` と `codeql.yml` で以下を実行します。

- CodeQL
- `cargo audit`
- `pip-audit`

## リリース

`release.yml` は以下を自動化します。

- `v*` タグと `Cargo.toml` / `pyproject.toml` の version 整合確認
- Linux / macOS / Windows wheel の生成
- sdist の生成
- GitHub Release の作成と artifact 添付
- PyPI trusted publishing による配布

PyPI 配布には GitHub Actions 環境 `pypi` と trusted publisher の事前設定が必要です。

## 依存更新

Dependabot で Cargo / GitHub Actions / Python 開発依存を週次更新し、reviewer を自動付与します。

## pre-commit

`.pre-commit-config.yaml` では `fp-checker`, `cargo fmt`, `cargo clippy` を通常フックにし、`cargo test` と report schema validation を manual フックで実行できます。
