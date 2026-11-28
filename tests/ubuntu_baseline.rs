//! The repository follows the Ubuntu LTS. Toolchains come from the Ubuntu APT
//! repositories as unversioned packages: within a release the package list is
//! frozen, so they give the series the release ships, and the next release's
//! series on their own when GitHub moves `ubuntu-latest`.

use std::fs;

// Cargo runs integration tests with the package root as the working directory, so
// the paths below are fixed, relative to the repository.
fn read(path: &str) -> String {
    fs::read_to_string(path).expect("file should be readable")
}

fn workflows() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(".github/workflows").expect("workflows directory") {
        let path = entry.expect("directory entry").path();
        let name = path
            .file_name()
            .expect("file name")
            .to_string_lossy()
            .into_owned();
        if name.ends_with(".yml") || name.ends_with(".yaml") {
            found.push((
                name,
                fs::read_to_string(&path).expect("workflow should be readable"),
            ));
        }
    }
    found
}

/// Package arguments of every `ubuntu-toolchain.sh` call in the workflows.
fn toolchain_packages() -> Vec<(String, String)> {
    let mut packages = Vec::new();
    for (file, text) in workflows() {
        for line in text.lines() {
            if let Some((_, args)) = line.split_once("ubuntu-toolchain.sh") {
                for token in args.split_whitespace() {
                    packages.push((file.clone(), token.trim_matches('\'').to_string()));
                }
            }
        }
    }
    packages
}

#[test]
fn jobs_run_on_the_latest_ubuntu_runner() {
    for (file, text) in workflows() {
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
    for (file, text) in workflows() {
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
    let script = read(".github/scripts/ubuntu-toolchain.sh");
    assert!(script.contains("apt-get update"));
    assert!(script.contains("was not installed from the Ubuntu archive"));
    assert!(
        script.contains("highest priority") || script.contains("top = priority"),
        "the source APT prefers decides, not any source of the version"
    );
    assert!(
        script.contains("o=Ubuntu"),
        "sources are recognised by Origin: the runner reaches the archive through mirror+file:, so the URI says nothing"
    );
}

#[test]
fn rust_comes_with_all_four_packages_ubuntu_splits_it_into() {
    let ci = read(".github/workflows/ci.yml");
    for package in ["rustc", "cargo", "rustfmt", "rust-clippy"] {
        let installed = ci
            .lines()
            .filter(|line| line.contains("ubuntu-toolchain.sh"))
            .any(|line| line.split_whitespace().any(|token| token == package));
        assert!(installed, "ci.yml does not install {package}");
    }
}

#[test]
fn renovate_leaves_toolchains_to_apt_and_keeps_action_tags() {
    let renovate = read("renovate.json");
    assert!(
        renovate.contains("\"rustc\""),
        "toolchains must be excluded from Renovate"
    );
    assert!(
        renovate.contains("\"pinDigests\": false"),
        "actions must stay referenced by tag"
    );
    assert!(!renovate.contains("helpers:pinGitHubActionDigests"));
}

#[test]
fn the_baseline_is_documented_for_agents_and_linked_from_agents_md() {
    let doc = read("docs/agents/ubuntu-baseline.md");
    assert!(doc.contains("unversioned"));
    assert!(doc.contains("ubuntu-latest"));
    assert!(read("AGENTS.md").contains("docs/agents/ubuntu-baseline.md"));
}

#[test]
fn the_agent_documentation_is_not_published_on_the_site() {
    assert!(
        read("zensical.toml").contains("exclude_docs = \"agents/\""),
        "docs/agents is written for coding agents and must stay out of the site"
    );
}
