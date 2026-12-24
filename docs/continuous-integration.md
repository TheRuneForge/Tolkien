# Kontinuerlig integration

| Arbetsflöde | Vad det gör |
| --- | --- |
| CI (`ci.yml`) | `cargo fmt --check`, Clippy, tester och bygge, med Rust installerat från Ubuntus arkiv |
| Dokumentation (`docs.yml`) | Bygger dokumentationssajten vid pull requests och pushar till `main` och publicerar den på GitHub Pages från `main` |
| Release Please (`release-please.yml`) | Underhåller release-PR:en utifrån Conventional Commits; publicerar inte till crates.io |
| Fynd till issues (`fynd-till-issues.yml`) | Gör fynd från code scanning, Dependabot och code quality till issues |

Workflow-filerna använder läsbara release-taggar, och GitHubs Actions-policy kräver att `.github/workflows/actions.lock` låser dem till oföränderliga commits. Sammanslagning sker via GitHubs squash auto-merge; ingen merge-kö används. Se `REPO.md` för Ubuntu-verktygskedjan och paketpinnarna.
