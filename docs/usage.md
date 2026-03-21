# 使い方

## CLI

PyPI からインストール:

```bash
pip install fp-checker
```

ヘルプ:

```bash
fp-checker --help
```

```bash
python -m fp_checker --help
```

単一ファイル:

```bash
fp-checker check path/to/file.py
```

ディレクトリ:

```bash
fp-checker check path/to/project --format json
```

SARIF:

```bash
fp-checker check path/to/project --format sarif
```

ルール限定:

```bash
fp-checker check . --rule mutable_global_state,direct_io
```

custom rule 限定:

```bash
fp-checker check . --config .fp-checker.toml --rule no_eval,no_context_write
```

重大度しきい値:

```bash
fp-checker check . --fail-on error
```

## Python API

```python
import fp_checker

print(fp_checker.check_path("src", format="json"))
print(fp_checker.check_code("def f(items=[]):\n    return items"))
```

利用可能ルール一覧:

```python
import fp_checker

print(fp_checker.available_rules())
```

`check_path()` は設定ファイルの custom rule も解釈します。`format`, `fail_on`, `rule` などの引数を省略した場合は config 値をそのまま使います。
