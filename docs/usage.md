# 使い方

## CLI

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
