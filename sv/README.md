# Tolkien

**Adaptiv, modulär motor för tolkning och rendering av dokument.**

Tolkien syftar till att identifiera, förstå, bearbeta och presentera dokument utifrån deras format, ursprung, struktur och egenskaper. Designen ska stödja både historiska och moderna dokumentformat genom ett utbyggbart system av specialiserade komponenter.

Projektet är i ett tidigt utvecklingsskede. Arkitektur och implementation utvecklas i takt med att verkliga dokumentvarianter utforskas och stöds.

> Svensk kopia av [README.md](../README.md). Den engelska versionen gäller först.

## Nuvarande status

Repot innehåller för närvarande en minimal grund för ett Rust-program. Igenkänning av dokument, tolkning, semantisk representation, teman och rendering är inte implementerade ännu.

## Bygga och köra

Kräver Rust 1.93 eller nyare med Cargo.

```sh
cargo build
cargo run
cargo test
```

Det första programmet skriver ut applikationens namn och version. Det är en startpunkt för dokumentflödet, inte en fungerande dokumentläsare ännu.

## Repots uppbyggnad

- `src/lib.rs` är biblioteket: applikationens namn, version och beskrivning. `src/main.rs` är programmet som skriver ut dem.
- `tests/application.rs` testar programmet.
- `docs/` är dokumentationssajten. `docs/agents/` innehåller anteckningar för kodagenter och publiceras inte.
- `sv/` innehåller de svenska kopiorna av dokumentationen.
- `.github/` innehåller arbetsflödena nedan; `CODEOWNERS` ligger i repots rot.

## Kontinuerlig integration

| Arbetsflöde | Vad det gör |
| --- | --- |
| Rust CI (`ci.yml`) | Kör formatering, Clippy och tester för pull requests mot `dev` |
| Documentation (`docs.yml`) | Bygger dokumentations-PR:ar och publicerar GitHub Pages från `main` |
| Release Please (`release-please.yml`) | Underhåller release-PR:en utifrån Conventional Commits; publicerar inte till crates.io |

Workflow-actions använder valda release-taggar; upplösta commit-SHA:er registreras i `actions.lock`. Det finns ingen merge queue: när `dev` har tagits bort integreras utveckling och underhåll genom pull requests mot `main`.

## Dokumentation

Projektets dokumentation byggs med [Zensical](https://zensical.org/), installerat från PyPI i repots separata .venv-docs/. Detta är det enda dokumenterade undantaget från regeln om APT-only; Python och venv kommer fortfarande från Ubuntus APT-arkiv.

Instruktionerna förutsätter Ubuntu 26.04 LTS, som tillhandahåller Python 3.14 via APT. Ubuntu 24.04 innehåller inte dessa Python 3.14-paket.

```sh
sudo apt-get -o Acquire::Retries=3 install --allow-downgrades --yes --no-install-recommends 'python3=3.14.*' 'python3-venv=3.14.*'
python3 -m venv .venv-docs
.venv-docs/bin/python -m pip install -r requirements-docs.txt
.venv-docs/bin/zensical serve --config-file zensical.toml
```

Dokumentationen kan byggas lokalt med `.venv-docs/bin/zensical build --config-file zensical.toml --strict --clean`. Ändringar byggs i pull requests och publiceras på GitHub Pages från `main`.

## Utvecklingsprinciper

- Anpassa bearbetning och presentation efter de egenskaper som upptäcks i varje dokument.
- Håll kärnan liten och gör formatspecifika förmågor utbyggbara.
- Bevara källans semantik och ursprung så långt det går.
- Gör bevis och osäkerhet i igenkänningen granskningsbara.
- Ge tydliga användaröverstyrningar och säkra återställningsvägar.
- Lägg till stöd stegvis och validera varje dokumentvariant från början till slut.

Se [CONTRIBUTING.md](CONTRIBUTING.md) för lokala kontroller och commit-konventioner.

## Licens

Licensierad under [Apache License, Version 2.0](../LICENSE).
