# Repository maintenance

GitHub (`debruijn/intfloat`, remote `origin`) is the CI host. Prepare changes
on topic branches for review against `main`. The existing sync workflow
mirrors refs and deletions to GitLab using `TARGET_TOKEN`; compare both hosts
before synchronizing work from another device. Do not overwrite unique work.

## Toolchains and CI

The declared MSRV is Rust 1.71.0, verified with unit tests and doctests.
This is the supported baseline, not a claim that every older compiler fails.
CI uses `ubuntu-24.04`, SHA-pinned actions, read-only permissions, and the
shared Rust setup action for installation and caching. It builds/tests on
the MSRV and stable and checks packaging on stable. Commit `Cargo.lock`;
routine validation uses `--locked`.

Formatting and Clippy are explicitly advisory until existing findings are
resolved. Their failures appear in logs, workflow warnings, and the job
summary; passing build jobs do not mean the crate passes strict quality checks.
Existing Clippy findings include derived Hash with manually implemented
PartialEq. Review that behavior separately before changing library semantics.
After the backlog is fixed, remove `continue-on-error` and make quality
required. Source cleanup is not part of this management-only alignment.

Use [releasing](releasing.md) for local validation and manual publication.
No Python environment is required.
