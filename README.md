# Tolkien

**Adaptive, modular document interpretation and rendering engine.**

Tolkien aims to identify, understand, process, and present documents according to their formats, origins, structures, and characteristics. Its design is intended to support historical and modern document formats through an extensible system of specialized components.

The project is in its initial development stage. The architecture and implementation will evolve as real document variants are explored and supported.

## Current status

The repository currently contains a minimal Rust application foundation. Document recognition, parsing, semantic representation, theming, and rendering are not implemented yet.

## Build and run

Requires Rust 1.93 or newer with Cargo.

```sh
cargo build
cargo run
cargo test
```

The initial executable prints the application name and version. This is a starting point for the document-processing pipeline, not a functional document reader yet.

## Repository layout

- `src/lib.rs` is the library crate: the application name, version and description. `src/main.rs` is the executable that prints them.
- `tests/application.rs` tests the executable.
- `docs/` is the documentation site. `docs/agents/` holds notes for coding agents and is not published.
- `sv/` holds the Swedish copies of the documentation.
- `.github/` holds the workflows below; `CODEOWNERS` is at the repository root.

## Continuous integration

| Workflow | What it does |
| --- | --- |
| Rust CI (`ci.yml`) | Runs formatting, Clippy and tests for pull requests targeting `dev` |
| Documentation (`docs.yml`) | Builds documentation pull requests and deploys GitHub Pages from `main` |
| Release Please (`release-please.yml`) | Maintains the release pull request from Conventional Commits; it does not publish to crates.io |

Actions are locked to commit SHAs in `actions.lock`. There is no merge queue: development is integrated through pull requests to `dev`, and releases are made from `main`.

## Documentation

The project documentation is built with [MkDocs](https://www.mkdocs.org/), installed from the Ubuntu archive.

```sh
sudo apt-get install mkdocs
mkdocs serve
```

The documentation site can be built locally with `mkdocs build --strict --clean`. Changes to the documentation are built in pull requests and deployed to GitHub Pages from `main`.

## Development principles

- Adapt processing and presentation to the characteristics detected in each document.
- Keep the core small and make format-specific capabilities extensible.
- Preserve source semantics and provenance wherever possible.
- Make detection evidence and uncertainty inspectable.
- Provide explicit user overrides and safe recovery paths.
- Add support incrementally, validating each document variant end to end.

See [CONTRIBUTING.md](CONTRIBUTING.md) for local checks and commit conventions.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).

## Tools & open-source support

These projects use and benefit from developer tools and services from [GitHub](https://github.com/), [Cloudflare](https://www.cloudflare.com/), [CodeRabbit](https://www.coderabbit.ai/oss), [DeepSource](https://deepsource.com/), [Mend Renovate](https://github.com/apps/renovate), [Semgrep](https://semgrep.dev/), [Slack](https://slack.com/), [Socket](https://socket.dev/), [SonarSource](https://www.sonarsource.com/open-source/), [Docker](https://www.docker.com/), [OpenAI](https://openai.com/) and [Anthropic](https://www.anthropic.com/). Some provide free services for public repositories; others operate general free tiers or selective open-source programmes.

See [SPONSORS.md](SPONSORS.md) for official programme links, details and eligibility. This acknowledgement distinguishes free product access from confirmed cash sponsorships.
