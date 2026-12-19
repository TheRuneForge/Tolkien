# REPO.md

Fakta, konventioner och kommandon för det här repositoryt. Regler för hur agenter arbetar finns i `AGENTS.md` och läggs inte till eller åsidosätts här.

## Om repositoryt

Tolkien är en adaptiv, modulär motor för tolkning och rendering av dokument. Repositoryt innehåller en minimal Rust-grund: ett bibliotek och en körbar fil. Dokumentigenkänning, tolkning, semantisk representation, teman och rendering är inte implementerade än.

- Språk: Rust, edition 2024, `rust-version = "1.93"`.
- Paket: `tolkien`, licens Apache-2.0. Inga beroenden i `Cargo.toml`.
- `Cargo.lock` är incheckad.
- Standardbranch: `main`.

## Struktur

| Sökväg | Innehåll |
|---|---|
| `src/lib.rs` | Biblioteket: namn, version och beskrivning från Cargo. |
| `src/main.rs` | Den körbara filen, som skriver ut namn, version och beskrivning. |
| `tests/application.rs` | Integrationstest av den körbara filen. |
| `docs/` | Dokumentationswebbplatsen (Zensical). För människor som vill klona repositoryt och köra koden. |
| `zensical.toml` | Konfiguration och navigation för dokumentationen. |
| `requirements-docs.txt` | Låsta beroenden för dokumentationsverktygen. |
| `.github/` | Workflows, `actions.lock` och Dependabot-konfiguration. |
| `release-please-config.json`, `.release-please-manifest.json` | Konfiguration och version för release-please. |
| `CHANGELOG.md` | Skrivs automatiskt av release-please. |
| `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `LICENSE` | Projektdokument för människor. |

## Lokala kontroller

Följande kommandon motsvarar det som CI kör. Kör dem från repositoryts rot.

### Rust

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo build --all-targets --all-features
```

### Dokumentation

```sh
python3 -m venv .venv-docs
.venv-docs/bin/pip install --require-hashes -r requirements-docs.txt
.venv-docs/bin/zensical build --clean --strict
```

Förhandsgranska lokalt med `.venv-docs/bin/zensical serve`. `.venv-docs/` och `site/` är ignorerade av Git.

### Nya tystningsdirektiv

CI stoppar nya direktiv som tystar skannrar eller lintare i en PR. Samma kontroll lokalt, mot den checkade branchens ändringar jämfört med `origin/main` (ingen träff betyder godkänt):

```sh
P=$(sed -n "s/.*grep -Ei '\(.*\)' <<<.*/\1/p" .github/workflows/no-suppressions.yml)
git fetch origin
git diff -U0 origin/main...HEAD -- . ':!.github/workflows/no-suppressions.yml' | grep -Ei "$P" && echo "Fel: nya tystningsdirektiv" || echo "OK"
```

### Skannrar

Repositoryts filer definierar inga andra kontroller än de ovan. Inga säkerhets-, beroende- eller hemlighetsskannrar är definierade i repositoryt. Skanning som körs på GitHub är inställningar utanför repositoryt och beskrivs inte här.

## Verktygskedja

Linux-jobb använder `ubuntu-latest` (Ubuntu 26.04 LTS). Behåll den flytande etiketten och ersätt den inte med en fast version. Systemverktyg kommer från Ubuntu APT och är låsta till MAJOR.MINOR.*. Patchnivåer och Ubuntu-revisioner följer det senaste matchande arkivet. Dependabot har inget APT-ekosystem och uppdaterar inte dessa paket.

| Paket | Version | Workflow |
|---|---|---|
| nodejs | 22.22.* | docs.yml |
| python3, python3.14, python3.14-minimal | 3.14.* | docs.yml |
| libpython3.14-minimal, libpython3.14-stdlib | 3.14.* | docs.yml |
| python3-venv, python3.14-venv | 3.14.* | docs.yml |
| rustc, rustc-1.93 | 1.93.* | ci.yml |
| cargo, cargo-1.93 | 1.93.* | ci.yml |
| rustfmt, rustfmt-1.93 | 1.93.* | ci.yml |
| rust-clippy, rust-1.93-clippy | 1.93.* | ci.yml |

- Håll versionerade och oversionerade Rust-paket på samma MAJOR.MINOR, och håll `rust-version` i `Cargo.toml` i linje med dem. En delvis uppdatering kan få APT att misslyckas eller blanda verktygsversioner.
- Lägg inte till verktygsinstallerande actions, nedladdade binärer eller andra paketkällor.
- Zensical är det enda PyPI-undantaget. Det installeras tillsammans med hela det låsta beroendeuppsättningen från `requirements-docs.txt` i en isolerad virtuell miljö: `.venv-docs/` lokalt, under `RUNNER_TEMP` i docs-workflowen. Python och stödet för virtuella miljöer kommer från Ubuntu APT.

## Dokumentation

- Byggs med Zensical. Konfiguration och navigation ligger i repositoryt (`zensical.toml`) och valideras med samma byggkommando som CI (`--strict`).
- Hela den låsta beroendeuppsättningen för dokumentationsverktygen ligger i `requirements-docs.txt`. Blanda den inte med applikationens beroenden.
- Dokumentationen publiceras till GitHub Pages från `main`.

## Versioner, releaser och beroenden

- release-please (`release-type: rust`, paket `tolkien`) läser Conventional Commits på `main`, underhåller en release-PR och uppdaterar `Cargo.toml`, `.release-please-manifest.json` och `CHANGELOG.md`. Taggar har prefixet `v`. Inget publiceras till crates.io.
- `feat:` ger minor, `fix:` ger patch och `!` eller en `BREAKING CHANGE:`-fotnot ger major. Andra typer är `docs`, `test`, `refactor`, `ci` och `chore`.
- Dependabot kontrollerar `github-actions`, `cargo` och `pip` varje vecka (måndagar, Europe/Stockholm) med sju dagars cooldown. Commit-prefix är `chore`.
- Workflows använder läsbara releasetaggar. `.github/workflows/actions.lock` skapas av `gh actions-lock` och redigeras inte för hand.

## Konventioner

- Håll kärnan liten och validera mot konkreta dokumentvarianter i stället för att införa generella abstraktioner utan påvisat behov.
- Lägg inte personuppgifter i kod eller dokumentation. Använd generiska platshållare.
- Håll repositoryspecifik dokumentation korrekt. Beskriv inte workflows eller automation som inte finns.
