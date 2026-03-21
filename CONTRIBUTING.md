# Contributing

## 前提

- Rust stable
- Python 3.9 以上
- `maturin`

## セットアップ

```bash
cargo check
cargo test
```

Python バインディングを確認する場合:

```bash
maturin develop --manifest-path crates/fp_checker_py/Cargo.toml
python3 -c "import fp_checker"
```

## 変更時の確認

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## コーディング方針

- コメントは日本語で書く
- 公開 API は JSON 出力を意識する
- parser への密結合を避け、`fp_checker_core` のドメイン型を経由する
