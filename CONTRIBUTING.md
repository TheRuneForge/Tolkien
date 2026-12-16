# Contributing

Tolkien is being developed incrementally. Changes should preserve a small core
and be validated against concrete document variants rather than introducing
general abstractions without a demonstrated need.

## Local checks

Before opening a pull request, run:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

Documentation can be previewed locally with:

Use the TOML configuration in `zensical.toml`; do not switch this build back to YAML while the pinned PyYAML dependency is affected by CVE-2026-142207.

These instructions target Ubuntu 26.04 LTS, which provides Python 3.14 through APT. Ubuntu 24.04 does not provide these Python 3.14 packages.

```sh
sudo apt-get -o Acquire::Retries=3 install --allow-downgrades --yes --no-install-recommends 'python3=3.14.*' 'python3-venv=3.14.*'
/usr/bin/python3 -m venv .venv-docs
.venv-docs/bin/python -m pip install --disable-pip-version-check -r requirements-docs.txt
.venv-docs/bin/zensical serve --config-file zensical.toml
```

Build the documentation with `.venv-docs/bin/zensical build --config-file zensical.toml --strict --clean`.
## Commit messages and semantic versioning

Use [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` for new functionality (SemVer minor).
- `fix:` for bug fixes (SemVer patch).
- `feat!:` or another type with `!` for breaking changes (SemVer major).
- `docs:`, `test:`, `refactor:`, `ci:`, and `chore:` for other changes.

A `BREAKING CHANGE:` footer can also declare a breaking change.

Release Please reads commits merged into `main`, maintains a release pull
request, updates the Rust package version and changelog, and creates a GitHub
release when that release pull request is merged. It does not publish the
project to crates.io.
