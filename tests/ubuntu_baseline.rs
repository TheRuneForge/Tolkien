//! The repository follows the Ubuntu LTS. Toolchains come from the Ubuntu APT
//! repositories as unversioned packages: within a release the package list is
//! frozen, so they give the series the release ships, and the next release's
//! series on their own when GitHub moves `ubuntu-latest`.

use std::fs;
use std::path::{Path, PathBuf};

/// Cargo runs integration tests with the package root as working directory, so
/// relative paths need no environment-derived base.
fn root() -> PathBuf {
    PathBuf::from(".")
}

fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(root().join(path)).expect("file should be readable")
}

/// Every workflow file. The list is explicit so that file contents are never
/// read through a path taken from a directory listing; the last test in this
/// file fails when a workflow is added or removed without updating it.
const WORKFLOWS: [&str; 7] = [
    "assign.yml",
    "build.yml",
    "ci.yml",
    "docs.yml",
    "labeler.yml",
    "release-please.yml",
    "security-alert-issues.yml",
];

fn workflows() -> Vec<(String, String)> {
    WORKFLOWS
        .iter()
        .map(|name| {
            (
                (*name).to_string(),
                read(format!(".github/workflows/{name}")),
            )
        })
        .collect()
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
fn dependabot_updates_actions_and_leaves_toolchains_to_apt() {
    assert!(
        !root().join("renovate.json").exists(),
        "Dependabot is the only dependency tool"
    );
    let dependabot = read(".github/dependabot.yml");
    for ecosystem in ["github-actions", "cargo", "pip"] {
        assert!(
            dependabot.contains(&format!("package-ecosystem: {ecosystem}")),
            "dependabot.yml has no {ecosystem} ecosystem"
        );
    }
    assert!(
        dependabot.contains("cooldown:"),
        "new releases wait before they are proposed"
    );
    for toolchain in ["apt", "rustc", "nodejs", "python3"] {
        assert!(
            !dependabot.contains(&format!("package-ecosystem: {toolchain}")),
            "toolchains come from the Ubuntu archive"
        );
    }
}

#[test]
fn every_action_is_pinned_by_sha_with_a_version_comment_and_is_in_the_lockfile() {
    let lock = read(".github/workflows/actions.lock");
    for (file, text) in workflows() {
        for line in text.lines() {
            let Some(rest) = line
                .trim_start()
                .trim_start_matches("- ")
                .strip_prefix("uses:")
            else {
                continue;
            };
            let rest = rest.trim();
            if rest.starts_with("./") {
                continue;
            }
            let (target, comment) = rest.split_once(" # ").unwrap_or((rest, ""));
            let (name, sha) = target.split_once('@').expect("uses has a ref");
            assert!(
                sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
                "{file}: {line} is not pinned to a full commit SHA"
            );
            assert!(
                comment.starts_with('v'),
                "{file}: {line} lacks a version comment"
            );
            let repo: Vec<&str> = name.split('/').take(2).collect();
            // The lockfile stores owner and repository in lower case, GitHub does not care.
            let key = format!("'{}@{sha}'", repo.join("/").to_lowercase());
            assert!(lock.contains(&key), "{key} is missing from actions.lock");
        }
    }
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

#[test]
fn the_workflow_list_matches_the_workflows_directory() {
    let mut listed: Vec<String> = fs::read_dir(root().join(".github/workflows"))
        .expect("workflows directory")
        .map(|entry| entry.expect("directory entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".yml") || name.ends_with(".yaml"))
        .collect();
    listed.sort();
    assert_eq!(listed, WORKFLOWS, "update WORKFLOWS");
}
