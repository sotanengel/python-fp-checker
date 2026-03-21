# ルール一覧

`fp-checker` は 2 層で結果を返します。

- function assessment: 関数ごとの `external_purity` と `implementation_style`
- diagnostic rules: 既存の flat なルール ID ベース警告

## Function assessments

### `external_purity`

関数が外部状態や effect boundary に触れるかを分類します。

- `pure`
- `impure_reads_external_state`
- `impure_writes_external_state`
- `impure_direct_io`
- `impure_nondeterministic`
- `impure_unknown_call`
- `impure_exceptional_control_dependency`

### `implementation_style`

関数内部の書き方を purity と分離して分類します。

- `no_reassignment`
- `has_reassignment`
- `reassignment_heavy`
- `has_mutation`
- `mutation_heavy`
- `imperative_style_high`

`assignment_overuse` などの legacy diagnostic は残りますが、再代入や local mutation の全体像はまず `implementation_style` を見る想定です。

## Diagnostic rules

## `mutable_global_state`

可変なグローバル状態の参照または更新を検出します。

## `assignment_overuse`

代入の多い関数を検出します。現在は 4 箇所以上を警告対象とします。

## `direct_io`

`print`, `input`, `open`, `Path.read_text`, `Path.write_text` などの直接 I/O を検出します。

## `non_deterministic_use`

`random.*`, `time.time`, `datetime.datetime.now`, `uuid.uuid4` などの非決定的要素を検出します。

## `external_state_side_effect`

属性代入、添字代入、`.append()`, `.save()`, `.commit()` など外部状態を変化させる呼び出しを検出します。ローカル collection への mutation は初期方針ではここに含めず、`implementation_style` 側へ寄せます。

## `mutable_default_argument`

`[]`, `{}`, `set()`, `list()` などのミュータブルなデフォルト引数を検出します。

## `direct_effectful_call`

`logging.*`, `requests.*`, `subprocess.*`, `print`, `open` のような副作用呼び出しを検出します。

## `global_nonlocal_usage`

`global` / `nonlocal` の使用を検出します。

## `hidden_mutation`

ローカル変数や引数に対する `.append()`, `.update()`, `.sort()` などの破壊的更新を検出します。

## `loop_side_effect`

ループ内での `print`, `open`, `requests.*`, `.append()`, 外部状態代入などの副作用を検出します。副作用の種類とネスト深度に応じて重み付けし、重いケースは `error` まで引き上げます。

## `exception_control_flow`

`raise` と `try/except` を組み合わせた例外ベースの制御フローを検出します。

## `class_method_side_effect`

クラスメソッド内での `self.*` / `cls.*` への代入や、インスタンス状態を変化させる呼び出しを検出します。

## `referential_transparency_break`

`eval`, `exec`, `os.getenv`, `os.environ`, `sys.argv` など、入力引数以外の暗黙依存や動的評価によって参照透過性を壊すパターンを検出します。

## `deprecated_api_use`

`logging.warn`, `locale.getdefaultlocale`, `datetime.datetime.utcnow` など、既知の非推奨 API 呼び出しを検出します。

## `parse_error`

構文エラーを Diagnostic として返します。プロセスはクラッシュしません。

## custom rules

設定ファイルの `custom_rules` で、組み込みルール以外の軽量ルールを追加できます。

- `target = "call"`: `eval`, `subprocess.run`, `requests.get` のような呼び出し名を検査
- `target = "name"`: `os.environ`, `settings.DEBUG` のような名前参照を検査
- `target = "attribute_write"`: `ctx.user`, `state.value` のような属性代入を検査

`message` と `hint` では `{match}` を使って一致文字列を埋め込めます。
