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
- `.github/` holds the workflows below.

## Continuous integration

| Workflow | What it does |
| --- | --- |
| Rust CI (`ci.yml`) | Runs formatting, Clippy and tests for pull requests targeting `dev` and `main` |
| Documentation (`docs.yml`) | Builds documentation pull requests and deploys GitHub Pages from `main` |
| Release Please (`release-please.yml`) | Maintains the release pull request from Conventional Commits; it does not publish to crates.io |

Workflow action references use release tags; resolved commit SHAs are recorded in `.github/workflows/actions.lock`. There is no merge queue: after `dev` is retired, development and maintenance are integrated through pull requests to `main`.

## Documentation

The project documentation is built with [Zensical](https://zensical.org/), installed from PyPI into the repository-local `.venv-docs/`. This is the documented exception to the APT-only toolchain rule; Python and venv still come from Ubuntu APT.

These instructions target Ubuntu 26.04 LTS, which provides Python 3.14 through APT. Ubuntu 24.04 does not provide these Python 3.14 packages.

```sh
sudo apt-get -o Acquire::Retries=3 install --allow-downgrades --yes --no-install-recommends 'python3=3.14.*' 'python3-venv=3.14.*'
/usr/bin/python3 -m venv .venv-docs
.venv-docs/bin/python -m pip install --disable-pip-version-check -r requirements-docs.txt
.venv-docs/bin/zensical serve --config-file zensical.toml
```

The documentation site can be built locally with `.venv-docs/bin/zensical build --config-file zensical.toml --strict --clean`. Documentation changes are built in pull requests and deployed to GitHub Pages from `main`.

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
  <a href="https://www.coderabbit.ai/oss">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://www.coderabbit.ai/content/assets/white-typemark.svg">
      <img src="https://www.coderabbit.ai/content/assets/orange-typemark.svg" width="280" alt="CodeRabbit">
    </picture>
  </a>
</p>

<p align="center"><strong>CodeRabbit · Open-source code review support</strong><br>
AI-powered pull-request reviews through CodeRabbit's open-source program for eligible public repositories.</p>

> **Transparency:** Product access, free plans and eligibility for open-source programs are not the same as direct financial sponsorship. This section does not imply a cash contribution or endorsement unless explicitly stated.

### Tools & services

| Area | Provider | Support or offering |
| --- | --- | --- |
| Code review & AI | [DeepSource](https://deepsource.com/pricing/) | Open-source plan for public repositories; AI Review and Autofix are usage-priced. |
| Code review & AI | [OpenAI / Codex](https://developers.openai.com/community/codex-for-oss) | Codex for Open Source accepts maintainer applications; benefits depend on selection. |
| Code review & AI | [Anthropic / Claude](https://claude.com/contact-sales/claude-for-oss) | Claude for Open Source offers benefits to selected eligible maintainers. |
| Security & quality | [Semgrep](https://semgrep.dev/pricing/) | Free Edition for code and supply-chain scanning; plan limits apply. |
| Security & quality | [Socket](https://socket.dev/use-case/open-source-security) | Open-source dependency risk analysis, with an optional local firewall product. |
| Security & quality | [SonarSource](https://www.sonarsource.com/open-source/) | SonarQube Cloud open-source offering for eligible projects. |
| Security & quality | [Mend / Renovate](https://github.com/apps/renovate) | Free Renovate GitHub app for public and private repositories; can also be self-hosted. |
| Infrastructure | [Cloudflare](https://www.cloudflare.com/lp/project-alexandria/) | Project Alexandria credits for qualifying projects; Workers Builds also has a free-plan allowance. |
| Infrastructure | [Docker](https://www.docker.com/community/open-source/-application/) | Sponsored Open Source program for eligible projects; approval is required. |
| Infrastructure & collaboration | [GitHub](https://github.com/) | Hosts the repositories and collaboration tools. GitHub Sponsors is a funding platform, not a sponsorship from GitHub. |
| Collaboration | [Slack](https://slack.com/pricing) | Free plan for team collaboration; a general free tier, not a dedicated open-source sponsorship. |

The tools and offers above are organization-wide acknowledgements; availability, eligibility and limits vary by provider and may change. Not every product is necessarily enabled in every repository.
