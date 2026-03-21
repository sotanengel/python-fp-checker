# Changelog

## [Unreleased]

## [0.1.7]

- Added concrete README examples for CLI and Python API usage, including sample outputs
- Updated the release workflow so PyPI publishing can proceed from the Linux wheel and sdist even if macOS or Windows wheel builds fail

## [0.1.6]

- Added concrete README examples for CLI and Python API usage, including sample outputs

## [0.1.5]

- Raised the Rust MSRV to 1.94 and updated `clap` / `assert_cmd`
- Raised the supported Python range to 3.12+ and updated CI to Python 3.12-3.14
- Removed the temporary Dependabot ignore rules for `clap` and `assert_cmd`

## [0.1.4]

- Unified built-in diagnostics, hints, fix hints, and SARIF rule descriptions in English
- Updated CLI help text to English for published binaries and wheels

## [0.1.3]

- CLI help に examples を追加し、最初の実行コマンドが分かるように改善

## [0.1.2]

- PyPI wheel に `fp-checker` CLI エントリポイントを追加
- `python -m fp_checker` でも CLI を実行できるように変更
- CI に CLI エントリポイント smoke test を追加

## [0.1.1]

- README を English-first の導線へ更新
- PyPI 向け description / URLs / classifiers を英語で整備

## [0.1.0]

- 設定ファイルを strict schema に変更し、unknown key をエラー化
- JSON report schema validation を追加
- GitHub Release / PyPI publish の自動化を追加
- `hidden_mutation`, `loop_side_effect`, `exception_control_flow` を追加
- ルールエンジンを registry ベースへ整理
- JSON 出力へ structured `fix_hint` を追加
- SARIF 出力を追加
- benchmark harness と pre-commit 強化を追加
- config 駆動の custom rule 機構を追加
- `class_method_side_effect`, `referential_transparency_break`, `deprecated_api_use` を追加
- `loop_side_effect` に重み付けと severity 変更を追加
- Rust workspace を初期化
- CLI / Python API を追加
- MVP ルールセットを実装
- Dev Container / CI / セキュリティ設定を追加
