# 品質とセキュリティ

## CI

`ci.yml` では以下を実行します。

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`
- `maturin build`
- wheel を `pip install` した上で Python import smoke test
- Ubuntu 上で Python `3.9` から `3.12` の Python API smoke test

## セキュリティ

`security.yml` と `codeql.yml` で以下を実行します。

- CodeQL
- `cargo audit`
- `pip-audit`

## リリース

タグ push 時に `release.yml` で配布用 artifact を生成します。

## 依存更新

Dependabot で Cargo / GitHub Actions / Python 開発依存を更新します。
