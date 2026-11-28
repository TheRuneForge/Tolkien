//! The repository follows the Ubuntu LTS. Toolchains come from the Ubuntu APT
//! repositories as unversioned packages: Ubuntu publishes only maintenance and
//! security updates for a release, so they give the series the release ships, and
//! the next release's series on their own when GitHub moves `ubuntu-latest`.
//!
//! The files are embedded when the test is compiled, so that no path is built at
//! run time. A workflow that is not in `WORKFLOWS` fails
//! `every_workflow_is_checked`, which says what to add.

use std::fs;

const WORKFLOWS: [(&str, &str); 4] = [
    ("ci.yml", include_str!("../.github/workflows/ci.yml")),
    ("docs.yml", include_str!("../.github/workflows/docs.yml")),
    (
        "release-please.yml",
        include_str!("../.github/workflows/release-please.yml"),
    ),
    (
        "security-alert-issues.yml",
        include_str!("../.github/workflows/security-alert-issues.yml"),
    ),
];
const CI: &str = include_str!("../.github/workflows/ci.yml");
const SCRIPT: &str = include_str!("../.github/scripts/ubuntu-toolchain.sh");
const RENOVATE: &str = include_str!("../renovate.json");
const DOC: &str = include_str!("../docs/agents/ubuntu-baseline.md");
const AGENTS: &str = include_str!("../AGENTS.md");
const ZENSICAL: &str = include_str!("../zensical.toml");

/// Package arguments of every `ubuntu-toolchain.sh` call in the workflows.
fn toolchain_packages() -> Vec<(&'static str, String)> {
    let mut packages = Vec::new();
    for (file, text) in WORKFLOWS {
        for line in text.lines() {
            if let Some((_, args)) = line.split_once("ubuntu-toolchain.sh") {
                for token in args.split_whitespace() {
                    packages.push((file, token.trim_matches('\'').to_string()));
                }
            }
        }
    }
    packages
}

#[test]
fn every_workflow_is_checked() {
    let mut on_disk: Vec<String> = fs::read_dir(".github/workflows")
        .expect("workflows directory")
        .map(|entry| entry.expect("directory entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".yml") || name.ends_with(".yaml"))
        .collect();
    on_disk.sort();
    let mut listed: Vec<&str> = WORKFLOWS.iter().map(|(name, _)| *name).collect();
    listed.sort();
    assert_eq!(
        on_disk, listed,
        "add the workflow to WORKFLOWS in tests/ubuntu_baseline.rs, with an include_str! of its file"
    );
}

#[test]
fn jobs_run_on_the_latest_ubuntu_runner() {
    for (file, text) in WORKFLOWS {
        for line in text.lines() {
            if let Some((_, label)) = line.split_once("runs-on:") {
                assert_eq!(
                    label.trim(),
                    "ubuntu-latest",
                    "{file} runs on {}",
                    label.trim()
                );
            }
        }
    }
}

#[test]
fn toolchains_are_not_installed_from_outside_the_ubuntu_archive() {
    for (file, text) in WORKFLOWS {
        for forbidden in [
            "actions/setup-python",
            "actions/setup-node",
            "rust-toolchain",
            "setup-bun",
        ] {
            assert!(
                !text.contains(forbidden),
                "{file} installs a toolchain with {forbidden}"
            );
        }
    }
}

#[test]
fn toolchain_packages_are_unversioned_so_they_follow_the_ubuntu_release() {
    let packages = toolchain_packages();
    assert!(!packages.is_empty(), "no toolchain packages are installed");
    for (file, package) in packages {
        assert!(!package.contains('='), "{file}: {package} pins a version");
        let versioned = ["python3.", "rustc-1", "cargo-1", "nodejs-", "openjdk-"]
            .iter()
            .any(|prefix| package.starts_with(prefix));
        assert!(!versioned, "{file}: {package} names a version");
    }
}

#[test]
fn the_toolchain_script_only_accepts_packages_from_the_ubuntu_archive() {
    assert!(SCRIPT.contains("apt-get update"));
    assert!(SCRIPT.contains("was not installed from the Ubuntu archive"));
    assert!(
        SCRIPT.contains("!(source in ubuntu)"),
        "every source that lists the installed version must be an Ubuntu source"
    );
    assert!(
        SCRIPT.contains("o=Ubuntu"),
        "sources are recognised by Origin: the runner reaches the archive through mirror+file:, so the URI says nothing"
    );
}

#[test]
fn rust_comes_with_all_four_packages_ubuntu_splits_it_into() {
    for package in ["rustc", "cargo", "rustfmt", "rust-clippy"] {
        let installed = CI
            .lines()
            .filter(|line| line.contains("ubuntu-toolchain.sh"))
            .any(|line| line.split_whitespace().any(|token| token == package));
        assert!(installed, "ci.yml does not install {package}");
    }
}

#[test]
fn renovate_leaves_toolchains_to_apt_and_keeps_action_tags() {
    assert!(
        RENOVATE.contains("\"rustc\""),
        "toolchains must be excluded from Renovate"
    );
    assert!(
        RENOVATE.contains("\"pinDigests\": false"),
        "actions must stay referenced by tag"
    );
    assert!(!RENOVATE.contains("helpers:pinGitHubActionDigests"));
}

#[test]
fn the_baseline_is_documented_for_agents_and_linked_from_agents_md() {
    assert!(DOC.contains("unversioned"));
    assert!(DOC.contains("ubuntu-latest"));
    assert!(AGENTS.contains("docs/agents/ubuntu-baseline.md"));
}

#[test]
fn the_agent_documentation_is_not_published_on_the_site() {
    assert!(
        ZENSICAL.contains("exclude_docs = \"agents/\""),
        "docs/agents is written for coding agents and must stay out of the site"
    );
}
