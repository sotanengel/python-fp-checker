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
```

サポート確認は GitHub Actions 上で Python `3.9` から `3.12` まで smoke test を実行します。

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
