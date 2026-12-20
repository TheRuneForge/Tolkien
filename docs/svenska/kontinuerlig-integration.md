# Kontinuerlig integration

| Arbetsflöde | Vad det gör |
| --- | --- |
| Rust CI (`ci.yml`) | `cargo fmt --check`, Clippy, tester och bygge, med Rust installerat från Ubuntus arkiv |
| Documentation (`docs.yml`) | Bygger dokumentationssajten vid ändringar i den och publicerar den på GitHub Pages från `main` |
| Release Please (`release-please.yml`) | Underhåller release-PR:en utifrån Conventional Commits; publicerar inte till crates.io |
| Security alert issues (`security-alert-issues.yml`) | Gör säkerhetslarm till issues |

Actions är pinnade med commit-SHA. Sammanslagning sker via GitHubs squash auto-merge; ingen merge-kö används. Se `REPO.md` för Ubuntu-verktygskedjan och paketpinnarna.
