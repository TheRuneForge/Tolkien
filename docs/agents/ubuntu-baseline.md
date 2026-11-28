# Ubuntu LTS baseline

This page is for coding agents and maintainers. It explains how the repository gets its toolchains, and why. Read it before you touch a runner label, a toolchain install or the Renovate rules.

## The rule

The repository follows the latest Ubuntu LTS and takes its toolchains from the Ubuntu APT repositories.

- Every job runs on `ubuntu-latest`. Do not write `ubuntu-26.04`, `ubuntu-24.04` or any other fixed label.
- Toolchains are installed with `sh .github/scripts/ubuntu-toolchain.sh <package> ...`, with the **unversioned** package names: `rustc`, `cargo`, `rustfmt`, `rust-clippy`, `python3`, `python3-venv`.
- Do not pin a version (`rustc=1.93.*`) and do not use a package whose name carries a version (`rustc-1.93`, `cargo-1.93`, `python3.14`).
- Do not use `dtolnay/rust-toolchain`, `actions/setup-python`, `actions/setup-node` or `oven-sh/setup-bun` to get a toolchain.

`tests/ubuntu_baseline.rs` enforces this. Do not weaken the test to make a change pass.

## Why

Within an Ubuntu release the packages are fixed when the release ships (the release notes list the versions). Afterwards Ubuntu updates them only under its Stable Release Update rules: fixes for high-impact bugs, security fixes (a separate procedure) and upstream microreleases. New feature versions are meant for backports instead ([SRU requirements](https://ubuntu.com/project/docs/SRU/reference/requirements)). That is why an unversioned package gives the series the release shipped. Two things move inside an LTS anyway. Python gets microreleases (22.04: 3.10.4 to 3.10.6). Rust has its own policy: the Rust team prepares newer toolchains as backports for the two previous LTS releases and keeps the three most recent versions ([Ubuntu: available Rust versions](https://ubuntu.com/developers/docs/reference/availability/rust)). In 22.04 that moved the unversioned `rustc` from 1.58.1 to 1.75.0 in `jammy-updates`. On 26.04 `rustc-1.97` is already in `resolute-updates` as a versioned package, while the unversioned `rustc` is still 1.93.1. So treat the series as stable, expect microreleases and, for Rust, newer toolchains, and make sure the code tolerates them. Taking whatever Ubuntu publishes for the release is what `apt update && apt upgrade` installs. On 26.04 that is Rust 1.93 and Python 3.14.

The same command keeps working when the release changes. When GitHub moves the `ubuntu-latest` label to the next LTS, the unversioned packages resolve to that release's series without any edit. A version pin would not: `rustc=1.93.*` stops existing on the next LTS and the build fails at the moment the label moves, on GitHub's schedule and not through a pull request.

There is a window of roughly six months between Ubuntu publishing a new LTS and GitHub moving `ubuntu-latest`. During it the runner stays on the old LTS and so do the packages. The two stay consistent with each other, which is the point of using the runner's own package list.

## How updates arrive

The only updates the toolchains take are the ones Ubuntu publishes for the release: maintenance and security fixes from `<release>-updates` and `<release>-security`. That is what `apt update && apt upgrade` and unattended-upgrades install. Renovate does not manage them. For the requested packages the install gives what `apt update && apt upgrade` would; it does not upgrade other installed packages, nor dependencies that are already satisfied.

Every CI run starts with `apt-get update` and installs the packages, so it gets the newest fix available at that moment. Runners are ephemeral, so there is nothing to patch in place and no unattended-upgrades daemon is needed. CI does not run a general `apt-get upgrade`: the runner image has third-party APT sources, and a general upgrade would take updates from them as well. Instead `ubuntu-toolchain.sh` checks after the install every source `apt-cache policy` lists for each installed package version (the dpkg status row aside) and fails unless all of them have `Origin: Ubuntu` in their Release file. It recognises the origin from the Release file and not from the URL, because the runner reaches the archive through `mirror+file:/etc/apt/apt-mirrors.txt` and because a third-party source can have `ubuntu` in its URL. It checks what `apt-cache policy` reports, not the bytes that `dpkg` unpacked, and a third-party source that offers the same version fails the check even if APT took the package from Ubuntu.

A new LTS is not a maintenance update. It arrives when GitHub moves `ubuntu-latest`.

## What Ubuntu 26.04 ships

Looked up in the archive (`resolute`, release pocket plus `resolute-updates` and `resolute-security`) when this was written. These are what the unversioned packages resolve to; do not copy them into a pin.

| Package | Version |
|---|---|
| rustc / cargo / rustfmt / rust-clippy | 1.93.1 |
| python3 | 3.14 (3.14.4 in `resolute-updates`) |
| nodejs / npm | 22.22.1 / 9.2.0 |
| golang-go | 1.26 |
| swiftlang | 6.1.3 |
| dotnet-sdk-10.0 | 10.0.105 (10.0.115 in updates) |
| gcc / cmake / git / jq / curl | 15.2 / 4.2.3 / 2.53 / 1.8.1 / 8.18 |

To look a package up yourself, read the package index of the suite, for example `https://archive.ubuntu.com/ubuntu/dists/resolute/universe/binary-amd64/Packages.xz`, and the same file under `resolute-updates` and `resolute-security`.

## Rust

Ubuntu's Rust has no `rustup`. `rustc`, `cargo`, `rustfmt` and `rust-clippy` are separate packages, so install all four for the format, lint, test and build steps. The crate uses edition 2024, which needs Rust 1.85 or newer; Ubuntu 26.04 ships 1.93.

## What is not from Ubuntu

Some tools are not in the Ubuntu archive. They keep their own pinned install and their own update flow in Renovate:

- zensical and its theme, installed with `pip` into a virtual environment. Ubuntu's Python refuses `pip install` outside one (PEP 668).
- Cargo tools that are not packaged, such as `cargo-nextest`.
- The workflow actions, referenced by tag and pinned by `actions.lock`.

Add a tool to this list only when it is genuinely missing from the Ubuntu archive. Check the package index first.

## Things that go wrong

- **The runner image has its own Rust and Python earlier on `PATH`** (`~/.cargo/bin` from rustup, the tool cache). The script appends `/usr/bin` to `GITHUB_PATH` so the packages it installs win. Keep that, and check the version in a step if you depend on it.
- **Reference actions by tag, not by commit SHA.** `gh actions-lock` rewrites a SHA in `uses:` to the tag and keeps the SHA in `actions.lock`. GitHub's documentation says SHA pinning in workflow files is no longer necessary with a lockfile, and that a lockfile satisfies the "Require actions to be pinned to a full-length commit SHA" policy for onboarded workflows. A `uses:` line that does carry a SHA needs a lock entry keyed by that SHA, which the tool does not write when a tag exists, so such a workflow fails at startup. Renovate is configured not to pin digests for that reason (`config:best-practices` would otherwise replace tags with SHAs).

## When the runner moves to the next LTS

Nothing needs changing in the repository, by design. If CI then fails, the cause is one of:

1. A new Rust or Python release that the code does not support yet. Fix the code.
2. A package that was renamed or dropped in the new release. Check the new package index and change the package name.
3. A tool from the list above that no longer works with the new toolchains. Update its pin.

Do not respond by pinning the runner label back. If it is unavoidable, say so in the pull request and set a date to remove it.
