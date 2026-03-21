# 機能概要

`fp-checker` は Python ソースコードを解析し、関数ごとに副作用や非決定性を検査するツールです。

## 提供する機能

- Python ファイル / ディレクトリの再帰検査
- `@fp_ignore` による関数単位の除外
- CLI と Python API の両提供
- text / JSON / SARIF 出力
- Diagnostic ごとの structured `fix_hint`
- 関数ごとの `external_purity` / `implementation_style` 評価
- 再代入や local mutation を purity と分離して報告
- `fail_on` は diagnostic だけでなく関数評価の severity にも反映
- assessment category ごとの severity override
- SARIF に関数単位 assessment result を含める
- `pyproject.toml` または `.fp-checker.toml` による設定
- 追加ルールを登録しやすい registry ベースのルールエンジン
- 設定ファイルだけで追加できる custom rule

## コア構成

- `fp_checker_core`: ドメインモデル、parser adapter、ルールエンジン、formatter
- `fp_checker_cli`: コマンドラインインターフェース
- `fp_checker_py`: PyO3 による Python バインディング
