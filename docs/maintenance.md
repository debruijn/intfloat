# Repository maintenance

GitHub (`debruijn/intfloat`, remote `origin`) is the CI host. Prepare changes
on topic branches for review against `main`. The existing sync workflow
mirrors refs and deletions to GitLab using `TARGET_TOKEN`; compare both hosts
before synchronizing work from another device. Do not overwrite unique work.

## Toolchains and CI

The declared MSRV is Rust 1.83.0, verified with unit tests and doctests.
This is the supported baseline, not a claim that every older compiler fails.
CI uses `ubuntu-24.04`, SHA-pinned actions, read-only permissions, and the
shared Rust setup action for installation and caching. It builds/tests on
the MSRV and stable and checks packaging on stable. Commit `Cargo.lock`;
routine validation uses `--locked`.

The lockfile uses autocfg 1.5.1 through num-traits 0.2.19; validate dependency
refreshes on both the declared MSRV and stable. Library consumers resolve
their own lockfiles and do not inherit this repository's lock.

Formatting and Clippy remain advisory in hosted CI by policy. Their failures
appear in logs, workflow warnings, and the job summary. The source follow-up
resolves the reproduced Rust 1.100.0 findings. Making hosted checks required
is a separate decision; no workflow or branch-protection change is implied.

Equality and hashing share normalized integer parts; ordering compares signs,
decimal magnitudes, and bounded integer significands. An internal i128 exponent
allows normalization beyond isize::MIN without changing stored values or public
constructors. No floating-point conversion is used for these operations.
The prior hash output and lexicographic ordering are intentionally not retained.
The 0.2.0 release candidate makes these observable changes explicit.

Iterator sums start from zero, the additive identity; empty iterators return
zero and nonempty sums no longer include an extra one. Regression tests cover
empty/singleton iterators, mixed scales in both orders, and cancellation.
Other arithmetic is unchanged. The remainder implementation retains a narrowly scoped
`suspicious_arithmetic_impl` allowance because subtraction is intentional in its
existing truncating-division formula; direct `%` tests exercise that code.
This is not a guarantee of general decimal-arithmetic correctness: mixed-scale
division/remainder semantics and arithmetic overflow remain separate
source-review items. In particular, `IntFloat::new(50, 1) %
IntFloat::new(2, 0)` yields zero rather than one. Summation still uses the
existing addition implementation and inherits its representable-range and
scale-rescaling limitations.

Use [releasing](releasing.md) for local validation and manual publication.
No Python environment is required.
