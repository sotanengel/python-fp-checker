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

[tool.fp_checker.purity]
enable = true
treat_unknown_calls_as = "warn_unknown"
self_attribute_reads_as_external_state = true
treat_local_mutation_as_impurity = false

[tool.fp_checker.purity.severity]
impure_reads_external_state = "warning"
impure_direct_io = "error"
impure_unknown_call = "warning"

[tool.fp_checker.style]
enable = true
reassignment_threshold = 3
mutation_threshold = 2
imperative_style_threshold = 8

[tool.fp_checker.style.severity]
has_reassignment = "info"
reassignment_heavy = "warning"
imperative_style_high = "error"

[tool.fp_checker.allowlists]
pure_calls = ["math.sqrt", "sum"]
impure_calls = ["requests.get"]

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
  `diagnostic` と関数単位 assessment の両方に適用されます
- `ignore_decorator_name`: 除外デコレータ名
- `rules`: 有効化するルール ID の配列
- `include`: 検査対象 glob
- `exclude`: 除外対象 glob
- `purity`: 外部純粋性評価の設定
- `style`: 内部実装スタイル評価の設定
- `allowlists`: 既知の pure / impure call 一覧
- `custom_rules`: 設定だけで追加する custom rule の配列

## `purity`

- `enable`: 外部純粋性評価の有効化
- `treat_unknown_calls_as`: `assume_pure`, `assume_impure`, `warn_unknown`, `require_annotation`
- `self_attribute_reads_as_external_state`: `self.*` / `cls.*` の読み取りを外部状態参照として扱う
- `treat_local_mutation_as_impurity`: ローカル mutation も purity 違反に寄せる
- `severity`: category ごとの severity override
  `pure`, `impure_reads_external_state`, `impure_writes_external_state`, `impure_direct_io`, `impure_nondeterministic`, `impure_unknown_call`, `impure_exceptional_control_dependency`

## `style`

- `enable`: 内部実装スタイル評価の有効化
- `reassignment_threshold`: `reassignment_heavy` 判定の閾値
- `mutation_threshold`: `mutation_heavy` 判定の閾値
- `imperative_style_threshold`: `imperative_style_high` 判定の閾値
- `severity`: category ごとの severity override
  `no_reassignment`, `has_reassignment`, `reassignment_heavy`, `has_mutation`, `mutation_heavy`, `imperative_style_high`

JSON 出力の `implementation_style.metrics` には `cumulative_reassignment_count` も含まれます。

## `allowlists`

- `pure_calls`: 純粋とみなす既知呼び出し
- `impure_calls`: 不純とみなす既知呼び出し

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
