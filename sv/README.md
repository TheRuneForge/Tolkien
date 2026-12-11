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
| Rust CI (`ci.yml`) | Kör formatering, Clippy och tester för pull requests mot `dev` som markerats redo för granskning; enbart dokumentationsändringar hoppas över |
| Documentation (`docs.yml`) | Bygger dokumentationen för dokumentations-PR:ar mot `dev` eller `main` och publicerar GitHub Pages från `main` |
| Release Please (`release-please.yml`) | Underhåller release-PR:en utifrån Conventional Commits; publicerar inte till crates.io |
| Stale cleanup (`stale.yml`) | Markerar inaktiva issues och pull requests som inaktuella, stänger dem efter 30 dagar och tar bort grenar för inaktuella pull requests |

Actions är låsta till commit-SHA:er i `actions.lock`. Det finns ingen merge queue: utvecklingen integreras genom pull requests mot `dev`, och releaser görs från `main`.

## Dokumentation

Projektets dokumentation byggs med [MkDocs](https://www.mkdocs.org/), installerat från Ubuntus arkiv.

```sh
sudo apt-get install mkdocs
mkdocs serve
```

Dokumentationen kan byggas lokalt med `mkdocs build --strict --clean`. Ändringar byggs i pull requests och publiceras på GitHub Pages från `main`.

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
