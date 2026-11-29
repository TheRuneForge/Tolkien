# Tolkien

**Adaptive, modular document interpretation and rendering engine.**

Tolkien aims to identify, understand, process, and present documents according to their formats, origins, structures, and characteristics. Its design is intended to support historical and modern document formats through an extensible system of specialized components.

The project is in its initial development stage. The architecture and implementation will evolve as real document variants are explored and supported.

## Current status

The repository currently contains a minimal Rust application foundation. Document recognition, parsing, semantic representation, theming, and rendering are not implemented yet.

## Build and run

Requires a stable Rust toolchain with Cargo.

```sh
cargo build
cargo run
cargo test
```

The initial executable prints the application name and version. This is a starting point for the document-processing pipeline, not a functional document reader yet.

## Repository layout

- `src/lib.rs` is the library crate: the application name, version and description. `src/main.rs` is the executable that prints them.
- `tests/application.rs` tests the executable; `tests/ubuntu_baseline.rs` checks that the workflows and the Dependabot configuration follow the Ubuntu LTS baseline.
- `docs/` is the documentation site. `docs/agents/` holds notes for coding agents and is not published.
- `.github/` holds the workflows below, `CODEOWNERS` and the toolchain script that the workflows call.

## Continuous integration

| Workflow | What it does |
| --- | --- |
| Rust CI (`ci.yml`) | `cargo fmt --check`, Clippy, tests and build, with Rust installed from the Ubuntu archive |
| Documentation (`docs.yml`) | Builds the documentation site on changes to it and deploys it to GitHub Pages from `main` |
| Release Please (`release-please.yml`) | Maintains the release pull request from Conventional Commits; it does not publish to crates.io |
| Security alert issues (`security-alert-issues.yml`) | Turns security alerts into issues |

Actions are pinned by commit SHA and recorded in `.github/workflows/actions.lock`. Merging goes through GitHub's native merge queue. See `docs/agents/ubuntu-baseline.md` for the Ubuntu baseline.

## Documentation

The project documentation is built with [Zensical](https://zensical.org/).

```sh
python -m pip install -r requirements-docs.txt
zensical serve
```

The documentation site can be built locally with `zensical build --clean`. Changes to documentation are built in CI and deployed to GitHub Pages from `main`.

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
