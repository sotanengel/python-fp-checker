# Security Policy

## サポート方針

現時点では `0.x` 系のみをサポート対象とします。

## 脆弱性の報告

脆弱性は公開 Issue に書かず、GitHub Security Advisory の private report またはリポジトリ管理者への非公開連絡で報告してください。

## 自動検査

- CodeQL
- `cargo audit`
- `pip-audit`

を GitHub Actions で実行する前提です。詳細は [docs/quality-and-security.md](docs/quality-and-security.md) を参照してください。
