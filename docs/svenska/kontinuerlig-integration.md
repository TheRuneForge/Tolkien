# Kontinuerlig integration

| Arbetsflöde | Vad det gör |
| --- | --- |
| Rust CI (`ci.yml`) | Kör `cargo fmt --all -- --check`, Clippy och tester för pull requests mot `dev` och `main` |
| Documentation (`docs.yml`) | Bygger dokumentationsändringar i pull requests och publicerar GitHub Pages från `main` när dokumentationssökvägar ändras |
| Release Please (`release-please.yml`) | Underhåller release-PR:en utifrån Conventional Commits; publicerar inte till crates.io |

Rust CI kan även köras manuellt. Draft-PR:er och ändringar som bara gäller titel eller beskrivning förbrukar ingen Rust CI-runner. Dokumentationsbyggen filtreras på sökvägar, hoppar över draft-PR:er och avbryter ersatta körningar. Rust installeras från Ubuntu APT utan versionspinnar; Python 3.14 är pinnad till major.minor för dokumentationsbygget.

Workflow-actions använder valda release-taggar; upplösta commit-SHA:er registreras i `.github/workflows/actions.lock`. Ingen merge-kö används. När `dev` har tagits bort integreras utveckling och underhåll genom pull requests mot `main`. Se `docs/agents/ubuntu-baseline.md` för Ubuntu-basen.
