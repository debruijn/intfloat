# Changelog

## [Unreleased]

## [0.2.0] - 2026-11-28

- Define representation-independent division with configurable decimal
  precision (9 places by default), nearest rounding with ties away from zero,
  and remainder semantics based on a quotient truncated toward zero. Division
  panics on zero divisors or when the rounded coefficient cannot be
  represented. Other arithmetic can overflow.
- Declare and test Rust 1.71.0 as the supported minimum toolchain.
- Qualify the public re-export to fix doctests on Rust 1.71.
- Align CI runners, action pins, advisory quality checks, and packaging checks.
- Document repository maintenance and manual release validation.
- Make hashing consistent with numeric equality across decimal scales, including
  zero; avoid rescaling overflow in equality.
- Replace representation-based ordering with exact numeric ordering across all
  supported bases and exponents. Hash output and mixed-scale ordering change.
- Add hash-collection, comparison-boundary, scaled-integer model, parsing, and
  remainder regression coverage; remove redundant clones and parsing branches.
- Fix iterator sums starting from one instead of zero, with empty, singleton,
  mixed-scale, and cancellation regression tests.
- Refresh the locked autocfg build dependency from 1.4.0 to 1.5.1.
- Raise the supported Rust minimum from 1.71.0 to 1.83.0.

Historical release notes have not been reconstructed. These entries describe
only the current maintenance changes.
