# Continuous integration

| Workflow | What it does |
| --- | --- |
| Rust CI (`ci.yml`) | `cargo fmt --check`, Clippy, tests and build, with Rust installed from the Ubuntu archive |
| Documentation (`docs.yml`) | Builds the documentation site on changes to it and deploys it to GitHub Pages from `main` |
| Release Please (`release-please.yml`) | Maintains the release pull request from Conventional Commits; it does not publish to crates.io |
| Security alert issues (`security-alert-issues.yml`) | Turns security alerts into issues |

Workflow files use readable release tags; GitHub's Actions policy requires `.github/workflows/actions.lock` to record immutable commit resolutions. GitHub auto-merge uses squash; there is no merge queue. See `REPO.md` for the Ubuntu toolchain and package pins.
