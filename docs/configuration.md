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

[[tool.fp_checker.custom_rules]]
id = "no_eval"
target = "call"
patterns = ["eval"]
message = "危険な呼び出し `{match}` を禁止しています。"
hint = "`{match}` を安全な parser へ置き換えてください。"
```

## 設定項目

- `format`: `text`, `json`, `sarif`
- `fail_on`: `info`, `warning`, `error`
- `ignore_decorator_name`: 除外デコレータ名
- `rules`: 有効化するルール ID の配列
- `include`: 検査対象 glob
- `exclude`: 除外対象 glob
- `custom_rules`: 設定だけで追加する custom rule の配列

## `custom_rules`

- `id`: custom rule ID。built-in rule と重複しない `snake_case`
- `target`: `call`, `name`, `attribute_write`
- `match_type`: `exact`, `prefix`, `suffix`, `contains`
- `patterns`: 一致対象の配列
- `message`: Diagnostic message。`{match}` を使うと一致文字列を埋め込み
- `severity`: `info`, `warning`, `error`
- `hint`: 任意。`fix_hint.suggested_action` にも反映
- `enabled`: 任意。既定値は `true`

未定義キーは設定エラーとして拒否されます。設定ファイルの typo を silent ignore しないためです。

CLI 引数が設定ファイルより優先されます。
