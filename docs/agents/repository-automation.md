# Repository automation

What the repository does by itself, and what it needs from the owner. Read this before changing a label, an assignee rule, the alert issues, the merge process or a dependency tool.

## Merging

- When a pull request is ready, enable auto-merge on it (`gh pr merge --auto --squash`). The queue updates the branch against `main`, runs the checks on the merge group and merges when everything is green.
- A pull request that changes `.github/workflows/`, the scripts they run in `.github/scripts/` or `.github/CODEOWNERS` itself needs a review by the owner named in `.github/CODEOWNERS`. Nothing else is covered, so other changes need no code-owner review.
- The ruleset requires the checks `Format, lint, test, and build` (`ci.yml`) and `Semgrep SAST` (`security.yml`). Both are meant to run on `merge_group` only. Until it is confirmed, check on the first pull request that goes through the queue after the rule was added that both ran on the merge group (Actions, event `merge_group`). If a check did not run, the pull request waits in the queue forever: fix the trigger of that workflow in a new draft pull request, and remove this note once both have run.
- The ruleset lives in the repository settings, not in a file. A workflow that gates a merge must also trigger on `merge_group`, or the queue never sees its result.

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

Dependabot (`.github/dependabot.yml`) updates the Cargo dependencies, the documentation tools and the workflow actions. It runs weekly, waits 7 days after a release (cooldown), groups minor and patch updates, labels the pull requests `dependencies`, assigns the owner and writes `chore(deps)` commits, which Release Please reads as conventional commits. Toolchains are not an ecosystem: they come from the Ubuntu archive (see `docs/agents/ubuntu-baseline.md`). Dependabot cannot enable auto-merge here (that needs `pull_request_target`, which is switched off), so the owner merges its pull requests through the queue.
Release Please (`release-please.yml`) maintains the release pull request; its commits follow Conventional Commits (see `CONTRIBUTING.md`).

## Workflow pins

Every action is pinned by commit SHA with the version in a comment.

The Semgrep image in `security.yml` is pinned by digest. Dependabot does not read `docker run` in a workflow, so nothing updates it. The owner updates the digest by hand in the same pull request as any other change to that command, and at least when Semgrep publishes a new release.
