# Continuous integration

| Workflow | What it does |
| --- | --- |
| Rust CI (`ci.yml`) | Runs `cargo fmt --all -- --check`, Clippy and tests for pull requests targeting `dev` and `main` |
| Documentation (`docs.yml`) | Builds documentation changes for pull requests and deploys GitHub Pages from `main` when documentation paths change |
| Release Please (`release-please.yml`) | Maintains the release pull request from Conventional Commits; it does not publish to crates.io |

Rust CI also supports manual runs. Draft pull requests and title- or description-only edits do not consume a Rust CI runner. Documentation builds are path-filtered, skip draft pull requests and cancel superseded runs. Rust is installed from Ubuntu APT without package-version pins; Python 3.14 is pinned to major.minor for the documentation build.

Workflow action references use release tags; resolved commit SHAs are recorded in `.github/workflows/actions.lock`. There is no merge queue. After `dev` is retired, development and maintenance are integrated through pull requests to `main`. See `docs/agents/ubuntu-baseline.md` for the Ubuntu baseline.
