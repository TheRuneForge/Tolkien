# Repository automation

What the repository does by itself, and what it needs from the owner. Read this before changing a label, an assignee rule, the alert issues, the merge process or a dependency tool.

## Merging

- When a pull request is ready, enable auto-merge on it (`gh pr merge --auto --squash`). The queue updates the branch against `main`, builds the merge group, runs the workflows that trigger on `merge_group` and merges it. If `ci.yml` is not green on the merge group, the pull request is not merged, so it gates every merge even though the ruleset lists no required check (see below).
- A pull request that changes `.github/workflows/`, the scripts they run in `.github/scripts/` or `.github/CODEOWNERS` itself needs a review by the owner named in `.github/CODEOWNERS`. Nothing else is covered, so other changes need no code-owner review.
- The ruleset has a required-status-checks rule with no check listed. `ci.yml` runs on `merge_group` only, and a required check that runs only there kept a pull request `blocked` before it could enter the queue. If a required check is wanted, the workflow must also run on `pull_request`.
- The ruleset lives in the repository settings, not in a file. A workflow that is to gate a merge must also trigger on `merge_group`, or the queue never sees its result.

## Labels

`.github/workflows/labeler.yml` runs on every pull request from the same repository.

- Path labels come from `.github/labeler.yml` (`actions/labeler` with `sync-labels`), so a label disappears when its files leave the pull request.
- Title labels come from the Conventional Commit prefix: `feat` gives `enhancement`, `fix` gives `bug`, `docs` gives `documentation`, `security` gives `security`, `deps` gives `dependencies`, and a `!` gives `breaking`. They are reconciled on every run, and labels that are not managed by the title are never removed.
- Pull requests from forks and from Dependabot are skipped: they get a read-only token, and `pull_request_target` is switched off on purpose. A maintainer labels those by hand.

## Assignees

`.github/workflows/assign.yml` assigns new pull requests and issues. It reads `.github/CODEOWNERS` from the target branch, assigns the owners of the changed files (last matching rule wins), falls back to every listed owner, and adds the author when the author is a person. An item that already has an assignee is left alone. The same skip rules as for labels apply.

## Security alert issues

`.github/workflows/security-alert-issues.yml` runs every six hours and on demand. It turns Dependabot, code scanning and secret scanning alerts into issues labelled `security-alert`, the alert kind and `severity:<level>`, reopens an issue whose alert comes back, and closes the issue (as completed) when its alert is fixed or dismissed. Every alert issue is assigned to the code owners from `.github/CODEOWNERS` and to the accounts that open the fixing pull requests: the logins in the repository variable `ALERT_WORKERS`. When the variable is not set, only the code owners are assigned. An open issue that lacks one of them gets it on the next run, and nobody is removed.

The default `GITHUB_TOKEN` cannot read alerts, so the workflow uses a GitHub App:

- Repository variable `ALERTS_APP_CLIENT_ID` and secret `ALERTS_APP_PRIVATE_KEY`.
- App permissions, read only: Dependabot alerts, code scanning alerts and secret scanning alerts.

Public repositories keep details out of the issue: a Dependabot issue carries only the alert number and severity, and secret scanning alerts are not turned into issues at all. Read those in the Security tab.

## Dependencies

Dependabot (`.github/dependabot.yml`) updates the Cargo dependencies and the workflow actions. It runs weekly, waits 7 days after a release (cooldown), groups minor and patch updates, labels the pull requests `dependencies`, assigns the owner and writes `chore(deps)` commits, which Release Please reads as conventional commits. Dependabot has no APT ecosystem: the toolchain and the documentation tool come from the Ubuntu archive, pinned to a major.minor version (see `docs/agents/ubuntu-baseline.md`). Dependabot cannot enable auto-merge here (that needs `pull_request_target`, which is switched off), so the owner merges its pull requests through the queue.
Release Please (`release-please.yml`) maintains the release pull request; its commits follow Conventional Commits (see `CONTRIBUTING.md`).

## Workflow pins

Every action is pinned by commit SHA with the version in a comment.
