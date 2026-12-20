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
- `docs/` är dokumentationssajten. Repots instruktioner och tekniska konventioner finns i rotfilerna `AGENTS.md` och `REPO.md`.
- `sv/` innehåller de svenska kopiorna av dokumentationen.
- `.github/` innehåller arbetsflödena nedan och `CODEOWNERS`.

## Kontinuerlig integration

| Arbetsflöde | Vad det gör |
| --- | --- |
| Rust CI (`ci.yml`) | `cargo fmt --check`, Clippy, tester och bygge, med Rust installerat från Ubuntus arkiv |
| Documentation (`docs.yml`) | Bygger dokumentationssajten vid ändringar i den och publicerar den på GitHub Pages från `main` |
| Release Please (`release-please.yml`) | Underhåller release-PR:en utifrån Conventional Commits; publicerar inte till crates.io |
| Security alert issues (`security-alert-issues.yml`) | Gör säkerhetslarm till issues |

Actions är pinnade med commit-SHA. Sammanslagning sker via GitHubs squash auto-merge; ingen merge-kö används. Se `REPO.md` för Ubuntu-verktygskedjan och paketpinnarna.

## Dokumentation

Projektets dokumentation byggs med [Zensical](https://zensical.org/), installerat i en virtuell miljö.

```sh
python3 -m venv .venv-docs
.venv-docs/bin/pip install --no-deps -r requirements-docs.txt
.venv-docs/bin/zensical serve
```

Sajten kan byggas lokalt med `.venv-docs/bin/zensical build --strict --clean`. Ändringar i dokumentationen byggs i CI och publiceras på GitHub Pages från `main`.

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
