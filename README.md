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
- `docs/` is the documentation site. Repository instructions and technical conventions are kept in the root `AGENTS.md` and `REPO.md` files.
- `sv/` holds the Swedish copies of the documentation.
- `.github/` holds the workflows below, and `CODEOWNERS`.

## Continuous integration

| Workflow | What it does |
| --- | --- |
| Rust CI (`ci.yml`) | `cargo fmt --check`, Clippy, tests and build, with Rust installed from the Ubuntu archive |
| Documentation (`docs.yml`) | Builds the documentation site on changes to it and deploys it to GitHub Pages from `main` |
| Release Please (`release-please.yml`) | Maintains the release pull request from Conventional Commits; it does not publish to crates.io |
| Security alert issues (`security-alert-issues.yml`) | Turns security alerts into issues |

Workflow files use readable release tags; GitHub's Actions policy requires `.github/workflows/actions.lock` to record immutable commit resolutions. GitHub auto-merge uses squash; there is no merge queue. See `REPO.md` for the Ubuntu toolchain and package pins.

## Documentation

The project documentation is built with [Zensical](https://zensical.org/), installed in a virtual environment.

```sh
python3 -m venv .venv-docs
.venv-docs/bin/pip install --no-deps -r requirements-docs.txt
.venv-docs/bin/zensical serve
```

The documentation site can be built locally with `.venv-docs/bin/zensical build --strict --clean`. Changes to documentation are built in CI and deployed to GitHub Pages from `main`.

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

## Sponsors & open-source support

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/company-dark.svg">
      <img src="docs/assets/sponsors/company-light.svg" width="800" alt="Company sponsor: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://deepsource.com/pricing/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/deepsource-dark.svg">
      <img src="docs/assets/sponsors/deepsource-light.svg" width="800" alt="Open-source support: DeepSource">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://developers.openai.com/community/codex-for-oss">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/openai-dark.svg">
      <img src="docs/assets/sponsors/openai-light.svg" width="800" alt="Open-source support: OpenAI / Codex">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://claude.com/contact-sales/claude-for-oss">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/anthropic-dark.svg">
      <img src="docs/assets/sponsors/anthropic-light.svg" width="800" alt="Open-source support: Anthropic / Claude">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://semgrep.dev/pricing/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/semgrep-dark.svg">
      <img src="docs/assets/sponsors/semgrep-light.svg" width="800" alt="Open-source support: Semgrep">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://socket.dev/use-case/open-source-security">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/socket-dark.svg">
      <img src="docs/assets/sponsors/socket-light.svg" width="800" alt="Open-source support: Socket">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.sonarsource.com/open-source/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/sonarsource-dark.svg">
      <img src="docs/assets/sponsors/sonarsource-light.svg" width="800" alt="Open-source support: SonarSource">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/apps/renovate">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/renovate-dark.svg">
      <img src="docs/assets/sponsors/renovate-light.svg" width="800" alt="Open-source support: Renovate">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.cloudflare.com/lp/project-alexandria/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/cloudflare-dark.svg">
      <img src="docs/assets/sponsors/cloudflare-light.svg" width="800" alt="Open-source support: Cloudflare">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.docker.com/community/open-source/-application/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/docker-dark.svg">
      <img src="docs/assets/sponsors/docker-light.svg" width="800" alt="Open-source support: Docker">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/github-dark.svg">
      <img src="docs/assets/sponsors/github-light.svg" width="800" alt="Open-source support: GitHub">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://slack.com/pricing">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/slack-dark.svg">
      <img src="docs/assets/sponsors/slack-light.svg" width="800" alt="Open-source support: Slack">
    </picture>
  </a>
</p>

<p align="center"><sub>Free plans and open-source program access are not direct financial sponsorship or endorsement.</sub></p>
