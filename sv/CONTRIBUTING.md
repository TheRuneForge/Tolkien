# Att bidra

> Svensk kopia av [CONTRIBUTING.md](../CONTRIBUTING.md). Den engelska versionen gäller först.

Tolkien utvecklas stegvis. Ändringar ska bevara en liten kärna och valideras mot konkreta dokumentvarianter i stället för att införa generella abstraktioner utan påvisat behov.

## Lokala kontroller

Kör följande innan du öppnar en pull request:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

Dokumentationen kan förhandsgranskas lokalt med:

Använd TOML-konfigurationen i `zensical.toml`; byt inte tillbaka till YAML medan den låsta PyYAML-versionen påverkas av CVE-2026-142207.

Instruktionerna förutsätter Ubuntu 26.04 LTS, som tillhandahåller Python 3.14 via APT. Ubuntu 24.04 innehåller inte dessa Python 3.14-paket.

```sh
sudo apt-get -o Acquire::Retries=3 install --allow-downgrades --yes --no-install-recommends 'python3=3.14.*' 'python3-venv=3.14.*'
/usr/bin/python3 -m venv .venv-docs
.venv-docs/bin/python -m pip install --disable-pip-version-check -r requirements-docs.txt
.venv-docs/bin/zensical serve --config-file zensical.toml
```

Bygg dokumentationen med `.venv-docs/bin/zensical build --config-file zensical.toml --strict --clean`.
## Commit-meddelanden och semantisk versionering

Använd [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` för ny funktionalitet (SemVer minor).
- `fix:` för buggrättningar (SemVer patch).
- `feat!:` eller en annan typ med `!` för brytande ändringar (SemVer major).
- `docs:`, `test:`, `refactor:`, `ci:` och `chore:` för övriga ändringar.

En `BREAKING CHANGE:`-fotnot kan också deklarera en brytande ändring.

Release Please läser commits som slagits ihop i `main`, underhåller en release-PR, uppdaterar Rust-paketets version och ändringslogg samt skapar en GitHub-release när release-PR:en slås ihop. Den publicerar inte projektet till crates.io.
