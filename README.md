# Tolkien

**Adaptiv, modulär motor för tolkning och rendering av dokument.**

Tolkien syftar till att identifiera, förstå, bearbeta och presentera dokument utifrån deras format, ursprung, struktur och egenskaper. Designen ska stödja både historiska och moderna dokumentformat genom ett utbyggbart system av specialiserade komponenter.

Projektet är i ett tidigt utvecklingsskede. Arkitektur och implementation utvecklas i takt med att verkliga dokumentvarianter utforskas och stöds.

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
- `.github/` innehåller arbetsflödena nedan och Dependabot-konfigurationen.

## Kontinuerlig integration

| Arbetsflöde | Vad det gör |
| --- | --- |
| CI (`ci.yml`) | `cargo fmt --check`, Clippy, tester och bygge, med Rust installerat från Ubuntus arkiv |
| Dokumentation (`docs.yml`) | Bygger dokumentationssajten vid pull requests och pushar till `main` och publicerar den på GitHub Pages från `main` |
| Release Please (`release-please.yml`) | Underhåller release-PR:en utifrån Conventional Commits; publicerar inte till crates.io |
| Fynd till issues (`fynd-till-issues.yml`) | Gör fynd från code scanning, Dependabot och code quality till issues |

Workflow-filerna använder läsbara release-taggar, och GitHubs Actions-policy kräver att `.github/workflows/actions.lock` låser dem till oföränderliga commits. Sammanslagning sker via GitHubs squash auto-merge; ingen merge-kö används. Se `REPO.md` för Ubuntu-verktygskedjan och paketpinnarna.

## Dokumentation

Projektets dokumentation byggs med [Zensical](https://zensical.org/), installerat i en virtuell miljö.

```sh
python3 -m venv .venv-docs
.venv-docs/bin/pip install --require-hashes -r requirements-docs.txt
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

Licensierad under [Apache License, Version 2.0](LICENSE).

## Sponsorer och stöd till öppen källkod

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/company-dark.svg">
      <img src="docs/assets/sponsors/company-light.svg" width="800" alt="Företagssponsor: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://deepsource.com/pricing/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/deepsource-dark.svg">
      <img src="docs/assets/sponsors/deepsource-light.svg" width="800" alt="Stöd till öppen källkod: DeepSource">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://developers.openai.com/community/codex-for-oss">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/openai-dark.svg">
      <img src="docs/assets/sponsors/openai-light.svg" width="800" alt="Stöd till öppen källkod: OpenAI / Codex">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://claude.com/contact-sales/claude-for-oss">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/anthropic-dark.svg">
      <img src="docs/assets/sponsors/anthropic-light.svg" width="800" alt="Stöd till öppen källkod: Anthropic / Claude">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://semgrep.dev/pricing/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/semgrep-dark.svg">
      <img src="docs/assets/sponsors/semgrep-light.svg" width="800" alt="Stöd till öppen källkod: Semgrep">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://socket.dev/use-case/open-source-security">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/socket-dark.svg">
      <img src="docs/assets/sponsors/socket-light.svg" width="800" alt="Stöd till öppen källkod: Socket">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.sonarsource.com/open-source/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/sonarsource-dark.svg">
      <img src="docs/assets/sponsors/sonarsource-light.svg" width="800" alt="Stöd till öppen källkod: SonarSource">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/apps/renovate">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/renovate-dark.svg">
      <img src="docs/assets/sponsors/renovate-light.svg" width="800" alt="Stöd till öppen källkod: Renovate">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.cloudflare.com/lp/project-alexandria/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/cloudflare-dark.svg">
      <img src="docs/assets/sponsors/cloudflare-light.svg" width="800" alt="Stöd till öppen källkod: Cloudflare">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.docker.com/community/open-source/-application/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/docker-dark.svg">
      <img src="docs/assets/sponsors/docker-light.svg" width="800" alt="Stöd till öppen källkod: Docker">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/github-dark.svg">
      <img src="docs/assets/sponsors/github-light.svg" width="800" alt="Stöd till öppen källkod: GitHub">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://slack.com/pricing">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/slack-dark.svg">
      <img src="docs/assets/sponsors/slack-light.svg" width="800" alt="Stöd till öppen källkod: Slack">
    </picture>
  </a>
</p>

<p align="center"><sub>Gratisplaner och åtkomst till program för öppen källkod är varken direkt ekonomisk sponsring eller ett godkännande.</sub></p>
