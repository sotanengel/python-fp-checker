# 設定

`pyproject.toml` または `.fp-checker.toml` を利用できます。

## `pyproject.toml`

```toml
[tool.fp_checker]
format = "json"
fail_on = "warning"
ignore_decorator_name = "fp_ignore"
rules = ["mutable_global_state", "direct_io"]
include = ["src/**/*.py"]
exclude = ["tests/**/*.py"]
```

## 設定項目

- `format`: `text`, `json`, `sarif`
- `fail_on`: `info`, `warning`, `error`
- `ignore_decorator_name`: 除外デコレータ名
- `rules`: 有効化するルール ID の配列
- `include`: 検査対象 glob
- `exclude`: 除外対象 glob

未定義キーは設定エラーとして拒否されます。設定ファイルの typo を silent ignore しないためです。

CLI 引数が設定ファイルより優先されます。
