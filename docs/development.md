# 開発方法

## ローカル

```bash
cargo check
cargo test
```

Python バインディング:

```bash
python3 -m pip install -r requirements-dev.txt
maturin develop --manifest-path crates/fp_checker_py/Cargo.toml
python3 -c "import fp_checker"
.venv/bin/python tests/validate_report_schema.py
```

ベンチマーク:

```bash
cargo bench -p fp_checker_core
```

サポート方針は Rust `1.94+` / Python `3.12+` です。GitHub Actions では Python `3.12` から `3.14` まで smoke test を実行します。

## Dev Container

`.devcontainer/` を使うと Rust / Python / maturin / pre-commit が入った状態で開始できます。

起動後の代表コマンド:

```bash
cargo check
cargo test
python3 -c "import fp_checker"
```

## fixtures

統合テスト用サンプルは `tests/fixtures/` にあります。

## pre-commit

通常フック:

```bash
pre-commit run --all-files
```

重いフック:

```bash
pre-commit run --hook-stage manual cargo-test
pre-commit run --hook-stage manual validate-report-schema
```

## リリース手順

1. `Cargo.toml` と `pyproject.toml` の version を同じ値へ更新する
2. `CHANGELOG.md` を更新する
3. `git tag v<version>` を作成して push する
4. `release.yml` により GitHub Release と PyPI publish を実行する
