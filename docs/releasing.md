# Releasing intfloat

Releases are reviewed manually; routine CI does not publish crates.

1. Choose a Semantic Versioning release and update `Cargo.toml`.
2. Resolve and review the corresponding `Cargo.lock` change.
3. Move approved `[Unreleased]` changelog entries into a dated version heading.
4. Review the complete release diff and ensure quality findings have been
   explicitly reviewed. Advisory CI is not release approval.

Validate from the repository root:

```sh
cargo +1.71.0 test --all-targets --locked
cargo +1.71.0 test --doc --locked
cargo +stable test --all-targets --locked
cargo +stable test --doc --locked
cargo +stable fmt --all -- --check
cargo +stable clippy --all-targets --locked -- -D warnings
cargo +stable package --list --locked
cargo +stable publish --dry-run --locked
```

Packaging commands require a clean checkout. Inspect the file list for the
README, changelog, licenses, source, and release documentation. Confirm that
the crate builds without local-only files. Resolve or explicitly review
known quality failures before approving publication.

With explicit permission, place the reviewed release on `main`, create an
annotated `vMAJOR.MINOR.PATCH` tag, and publish from that tagged clean revision
with `cargo publish --locked`. Do not rewrite historical tags. Verify the
version on crates.io and its docs.rs build, then create matching GitHub release
notes from the changelog. The existing mirror workflow depends on a valid
`TARGET_TOKEN`; confirm its result after approved pushes.
