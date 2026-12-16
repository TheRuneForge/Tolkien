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
- `.github/` innehåller arbetsflödena nedan.

## Kontinuerlig integration

| Arbetsflöde | Vad det gör |
| --- | --- |
| Rust CI (`ci.yml`) | Kör formatering, Clippy och tester för pull requests mot `dev` och `main` |
| Documentation (`docs.yml`) | Bygger dokumentations-PR:ar och publicerar GitHub Pages från `main` |
| Release Please (`release-please.yml`) | Underhåller release-PR:en utifrån Conventional Commits; publicerar inte till crates.io |

Workflow-actions använder valda release-taggar; upplösta commit-SHA:er registreras i `.github/workflows/actions.lock`. Det finns ingen merge queue: när `dev` har tagits bort integreras utveckling och underhåll genom pull requests mot `main`.

## Dokumentation

Projektets dokumentation byggs med [Zensical](https://zensical.org/), installerat från PyPI i repots lokala `.venv-docs/`. Detta är det dokumenterade undantaget från regeln om APT-only; Python och venv kommer fortfarande från Ubuntus APT-arkiv.

Instruktionerna förutsätter Ubuntu 26.04 LTS, som tillhandahåller Python 3.14 via APT. Ubuntu 24.04 innehåller inte dessa Python 3.14-paket.

```sh
sudo apt-get -o Acquire::Retries=3 install --allow-downgrades --yes --no-install-recommends 'python3=3.14.*' 'python3-venv=3.14.*'
/usr/bin/python3 -m venv .venv-docs
.venv-docs/bin/python -m pip install --disable-pip-version-check -r requirements-docs.txt
.venv-docs/bin/zensical serve --config-file zensical.toml
```

Dokumentationen kan byggas lokalt med `.venv-docs/bin/zensical build --config-file zensical.toml --strict --clean`. Dokumentationsändringar byggs i pull requests och publiceras på GitHub Pages från `main`.
## Utvecklingsprinciper

- Anpassa bearbetning och presentation efter de egenskaper som upptäcks i varje dokument.
- Håll kärnan liten och gör formatspecifika förmågor utbyggbara.
- Bevara källans semantik och ursprung så långt det går.
- Gör bevis och osäkerhet i igenkänningen granskningsbara.
- Ge tydliga användaröverstyrningar och säkra återställningsvägar.
- Lägg till stöd stegvis och validera varje dokumentvariant från början till slut.

Se [CONTRIBUTING.md](CONTRIBUTING.md) för lokala kontroller och commit-konventioner.

## Sponsorer och stöd till öppen källkod

<p align="center">
  <a href="https://www.coderabbit.ai/oss">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://www.coderabbit.ai/content/assets/white-typemark.svg">
      <img src="https://www.coderabbit.ai/content/assets/orange-typemark.svg" width="280" alt="CodeRabbit">
    </picture>
  </a>
</p>

<p align="center"><strong>CodeRabbit · Stöd för kodgranskning i projekt med öppen källkod</strong><br>
AI-baserade pull request-granskningar genom CodeRabbits open source-program för kvalificerade publika repos.</p>

> **Transparens:** Produktåtkomst, kostnadsfria abonnemang och behörighet till open source-program är inte samma sak som direkt ekonomiskt stöd. Avsnittet innebär inte att en leverantör bidrar med pengar eller står bakom projektet, om det inte uttryckligen anges.

### Verktyg och tjänster

| Område | Leverantör | Stöd eller erbjudande |
| --- | --- | --- |
| Kodgranskning och AI | [DeepSource](https://deepsource.com/pricing/) | Open source-abonnemang för publika repos; AI Review och Autofix debiteras efter användning. |
| Kodgranskning och AI | [OpenAI / Codex](https://developers.openai.com/community/codex-for-oss) | Codex for Open Source tar emot ansökningar från projektunderhållare; förmåner beror på urval. |
| Kodgranskning och AI | [Anthropic / Claude](https://claude.com/contact-sales/claude-for-oss) | Claude for Open Source erbjuder förmåner till utvalda kvalificerade underhållare. |
| Säkerhet och kvalitet | [Semgrep](https://semgrep.dev/pricing/) | Free Edition för kod- och leveranskedjeanalys; begränsningar beror på abonnemang. |
| Säkerhet och kvalitet | [Socket](https://socket.dev/use-case/open-source-security) | Riskanalys av beroenden med en valfri lokal brandväggsprodukt. |
| Säkerhet och kvalitet | [SonarSource](https://www.sonarsource.com/open-source/) | Open source-erbjudande för SonarQube Cloud för kvalificerade projekt. |
| Säkerhet och kvalitet | [Mend / Renovate](https://github.com/apps/renovate) | Kostnadsfri Renovate GitHub-app för publika och privata repos; kan även driftas själv. |
| Infrastruktur | [Cloudflare](https://www.cloudflare.com/lp/project-alexandria/) | Project Alexandria-krediter för kvalificerade projekt; Workers Builds har också en kostnadsfri kvot. |
| Infrastruktur | [Docker](https://www.docker.com/community/open-source-application/) | Sponsringsprogram för projekt med öppen källkod; godkännande krävs. |
| Infrastruktur och samarbete | [GitHub](https://github.com/) | Värdtjänst för repos och samarbetsverktyg. GitHub Sponsors är en finansieringsplattform, inte sponsring från GitHub. |
| Samarbete | [Slack](https://slack.com/pricing) | Kostnadsfritt abonnemang för teamsamarbete; en allmän kostnadsfri nivå, inte ett särskilt open source-stöd. |

Verktygen och erbjudandena ovan är gemensamma erkännanden för organisationen; tillgänglighet, behörighet och begränsningar varierar mellan leverantörer och kan ändras. Alla produkter är inte nödvändigtvis aktiverade i varje repo.

## Licens

Licensierad under [Apache License, Version 2.0](../LICENSE).
