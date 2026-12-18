# Ubuntu baseline

This page is for coding agents and maintainers. Read it before you change a runner label, a package install in a workflow or the Dependabot configuration.

## The rule

- Every job on Linux runs on `ubuntu-latest`, which is Ubuntu 26.04 LTS (Resolute Raccoon, released April 2026). Do not write a fixed label such as `ubuntu-26.04`.
- A workflow installs only APT packages from the Ubuntu archive. No `pip`, no `npm`, no downloaded binaries, no container images, and no toolchain actions. The only other things a workflow uses are the GitHub-hosted actions pinned by commit SHA (checkout, labeler, Pages, Release Please and similar). They are not installed on the runner as packages.
- A package is pinned to the Ubuntu major.minor version, written with a wildcard in the `apt-get install` command (`package=X.Y.*`) and listed in the table below. The revision after that (the patch level and the Ubuntu revision, such as `ubuntu0.2`) floats: a job takes the newest one that `resolute`, `resolute-updates` and `resolute-security` offer, which is what unattended upgrades would take on a machine. Nothing else installs, checks or updates these packages: no script, no test, no bot.
- What the pinned packages depend on is resolved by apt from the archive as it is when the job runs, including the archive's security updates. `--allow-downgrades` is in the command because the runner image can already hold a newer version of a pinned package, and the pin has to win.
- `-o Acquire::Retries=3` makes apt retry a download that fails. Without it a single dropped connection to the archive fails the job (it did, on `security.ubuntu.com`).
- `echo /usr/bin >> "$GITHUB_PATH"` makes the installed programs come before the toolchains the runner image ships itself.
- Do not use `setup-node`, `setup-python`, `dtolnay/rust-toolchain` or similar actions for a toolchain.
- Dependabot does not manage these packages: it has no APT ecosystem. It updates the Cargo dependencies and the workflow actions (`.github/dependabot.yml`).
- The code must build with the pinned toolchain: `rust-version` in `Cargo.toml` is the pinned Rust major.minor (1.93), and edition 2024 needs at least 1.85.

## Reference: what Ubuntu says is new in 26.04

The page to point at is the Ubuntu 26.04 LTS release notes, [summary for LTS users](https://documentation.ubuntu.com/release-notes/26.04/summary-for-lts-users/) (last updated 14 October 2026), section "Development". It says, among other things:

> Python has been updated from version 3.12 to 3.14. … Rust has been updated from version 1.75 to 1.93, while 1.91 and 1.92 are also available. … OpenJDK has been updated from version 21 to 25.

The same page gives GCC 14 to 15.2, LLVM 18 to 21 and glibc 2.39 to 2.43. It does not mention Node.js, npm, pipx, pip or venv; for those the archive is the source. [Changes in 26.04.1](https://documentation.ubuntu.com/release-notes/26.04/1/) (point release 27 August 2026) lists bug fixes in Main and Restricted and mentions none of the packages below, so the point release did not change them.

For the exact version of one package, use `https://packages.ubuntu.com/resolute/<package>`, or the archive index `http://archive.ubuntu.com/ubuntu/dists/resolute/<main|universe>/binary-amd64/Packages.gz`. The release notes disagree with the archive on Go (1.25 in the notes, `golang-go` 1.26 in the archive). No Go is installed here.

## The packages

Versions were read from the Ubuntu archive indexes (`dists/resolute`, `dists/resolute-updates`, `dists/resolute-security`) on 2026-12-01. "Release version" is the version `resolute` shipped with. The pin matches every version that starts with it, so a newer revision from `resolute-updates` or `resolute-security` is taken as well.

| Package | Pin | Release version | Component | Installed by |
|---|---|---|---|---|
| `python3` | `3.14.*` | `3.14.3-0ubuntu2` | universe | `docs.yml` |
| `python3-venv` | `3.14.*` | `3.14.3-0ubuntu2` | universe | `docs.yml` |
| `rustc` | `1.93.*` | `1.93.1ubuntu1` | main | `ci.yml` |
| `rustc-1.93` | `1.93.*` | `1.93.1+dfsg-0ubuntu6` | main | `ci.yml` |
| `cargo` | `1.93.*` | `1.93.1ubuntu1` | main | `ci.yml` |
| `cargo-1.93` | `1.93.*` | `1.93.1+dfsg-0ubuntu6` | main | `ci.yml` |
| `rustfmt` | `1.93.*` | `1.93.1ubuntu1` | universe | `ci.yml` |
| `rustfmt-1.93` | `1.93.*` | `1.93.1+dfsg-0ubuntu6` | universe | `ci.yml` |
| `rust-clippy` | `1.93.*` | `1.93.1ubuntu1` | universe | `ci.yml` |
| `rust-1.93-clippy` | `1.93.*` | `1.93.1+dfsg-0ubuntu6` | universe | `ci.yml` |

`rustc`, `cargo`, `rustfmt` and `rust-clippy` hold no program themselves: they depend on the package that does (`rustc-1.93`, `cargo-1.93`, `rustfmt-1.93`, `rust-1.93-clippy`). Those are pinned too, so the pin holds the compiler version and not only the name.

## How Ubuntu changes a release

1. **A release is fixed when it ships.** The pocket `resolute` does not change after the release (its Release file is dated 23 April 2026). Anything newer is published in `resolute-updates` or `resolute-security`. A wildcard pin such as `1.93.*` therefore resolves to the newest matching revision in any of the three pockets, so two builds on different days can use different revisions.
2. **What is allowed into `-updates`.** Ubuntu's Stable Release Update rules ([Requirements](https://ubuntu.com/project/docs/SRU/reference/requirements)) allow updates for high-impact bugs: severe regressions, loss of user data, and packages that stop working because their environment changed. A few safe cases are added, such as an obviously safe patch to an application. New upstream versions with new features are not updated; a backport is requested instead. A new upstream microrelease (a bug-fix release such as 3.14.3 to 3.14.4) is acceptable when all of its changes qualify.
3. **Security fixes are a separate track** run by Ubuntu's security team and published in `-security`. They are outside the SRU process.
4. **Main and Universe.** Packages in Main get standard security maintenance, for 26.04 until May 2031. Security coverage for Universe comes through Expanded Security Maintenance with Ubuntu Pro, until May 2036 ([Ubuntu release cycle](https://ubuntu.com/about/release-cycle)). The "Component" column says which packages here are Universe. Universe packages are not all left without updates: in 24.04 `python3-pip`, `python3-venv`, `rustfmt` and `rust-clippy` received them, while `nodejs`, `npm` and `pipx` received none.
5. **Rust is delivered as versioned packages.** `rustc` is a thin package for the default version (1.93 on 26.04). Ubuntu lists 1.91, 1.92 and 1.93 as available on 26.04 ([Available Rust versions](https://ubuntu.com/developers/docs/reference/availability/rust)). A newer compiler arrives as a new package name (`rustc-1.9x`), not as a new version of `rustc`.

Examples of how Ubuntu changes a package within a release, read from the archive on 2026-11-30 (the Python rows are examples only; no workflow pins Python):

| Release | Package | Release version | In updates and security |
|---|---|---|---|
| 26.04 (7 months old) | python3.14 | 3.14.4-1 | 3.14.4-1ubuntu0.2: the same upstream version with a security revision |
| 24.04 (2.5 years old) | python3 | 3.12.3-0ubuntu1 | 3.12.3-0ubuntu2.1: the same upstream version |
| 24.04 | python3-pip | 24.0+dfsg-1ubuntu1 | 24.0+dfsg-1ubuntu1.3: the same upstream version |
| 24.04 | rustc, cargo, rustfmt, rust-clippy | 1.75.0+dfsg0ubuntu1-0ubuntu7 | 1.75.0+dfsg0ubuntu1-0ubuntu7.4: the same upstream version |
| 24.04 | nodejs, npm, pipx | 18.19.1+dfsg-6ubuntu5, 9.2.0~ds1-2, 1.4.3-1 | no update at all |

So within a release the upstream version of these packages mostly does not change. What arrives is a new Ubuntu revision (`ubuntu0.2`, `ubuntu1.3`, `0ubuntu7.4`) with security and bug fixes. Packages that only Universe covers, such as Node.js and npm, may get nothing.

## What a pin means here

- A pinned package stays on its major.minor version for the life of the release. A new patch release or Ubuntu revision that the archive publishes is taken on the next job run. A new major.minor (for example Rust 1.94) is never taken until the pin is changed.
- The packages the pinned ones depend on follow the archive, including its security updates.
- A tool that is not in the Ubuntu archive is not used. The documentation is the exception: Zensical comes from PyPI (`requirements-docs.txt`). The repository has no Semgrep workflow, because Semgrep is not in the Ubuntu 26.04 archive (checked in `dists/resolute` on 2026-12-01).

## Changing a version

- **Within 26.04.** Look up the major.minor in the archive, change it in every `apt-get install` command that names the package and in the table above, in the same pull request. Packages that Ubuntu builds together take the same major.minor: `rustc`, `rustc-1.93`, `cargo`, `cargo-1.93`, `rustfmt`, `rustfmt-1.93`, `rust-clippy` and `rust-1.93-clippy`; a pin on only one of them makes `apt-get install` fail or mixes compiler versions. Change `rust-version` in `Cargo.toml` with them. The version is on `https://packages.ubuntu.com/resolute-updates/<package>` (or `resolute-security`), in `apt-cache policy <package>` on a 26.04 machine, or in `http://archive.ubuntu.com/ubuntu/dists/resolute-updates/<main|universe>/binary-amd64/Packages.gz`.
- **A new release.** When GitHub moves `ubuntu-latest` to the next LTS, a pinned major.minor may not exist there and `apt-get install` fails. That failure is the signal. Look up the versions in the new release the same way, change the pins, `rust-version` and this page.
- Nothing checks the pins automatically.
