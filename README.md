# intfloat
Fast and simple hashable float alternative using ints

## Installing

```sh
$ cargo add intfloat
```

Alternatively, you can edit your `Cargo.toml` directly and run `cargo update`:

```toml
[dependencies]
intfloat = "0.2.0"
```

## Getting started

IntFloat can be used as a fast hashable float alternative, with a limited accuracy compared to f32/f64. To use it, call
it with IntFloat::from(x, y), with x the float you want to convert and y the number of decimal points you want to keep.

```rust
use intfloat::IntFloat;
let a = IntFloat::from(10 as f32, 0);
let b = IntFloat::from(5.2, 0);
assert_eq!(a, b+b);

let c = IntFloat::from(5.2, 1);
assert_ne!(b, c);
```

Internally, the float is represented by two integers z and y, such that x = z * 10^(-y), so for example 
5.2 = 52 * 10 ^ -1. 

Equality, hashing, and ordering use the numeric value rather than the stored
scale: `IntFloat::new(100, 2)` and `IntFloat::new(1, 0)` compare equal and
work as interchangeable hash-map keys. Comparisons are exact integer operations
and do not rescale into an overflowing integer or convert through floating point.
Numeric ordering replaces the earlier lexicographic representation ordering;
hash output also changes and is not a stable storage format.

Division truncates the integer coefficients before adjusting for scale, so
results can depend on the operands' representations. Remainder uses that
division and can also be incorrect: `IntFloat::new(50, 1) %
IntFloat::new(2, 0)` yields zero rather than one. Avoid these operations
when correct decimal arithmetic is required. Arithmetic can also overflow.

See the [docs](https://docs.rs/intervalues/) for more functions and details. Feel free to open an issue in case some
things are unclear.

## Motivation & goal
This package is implemented in the context of (and usable by) the package 
[intervalues](https://crates.io/crates/intervalues/). That package is used to track (combinations of) intervals between
points, for which an internal algorithm uses HashMaps. To support float as interval bounds as well, the input floats
need to be converted to a hashable float. An alternative to IntFloat is rust_decimal::Decimal, which is more mature
and feature-rich, but performs about 30% slower when used with intervalues::combine_intervals on large datasets, likely
due to the extra accuracy/granularity that Decimal can take into account.

This package aims to add a faster alternative when small discrepancies don't matter. For example, in many cases it is
fine to round a float to 4 decimal places, which can accurately be represented by IntFloat(..., 4).

## Development and maintenance

The declared MSRV is Rust 1.83.0. CI tests the MSRV and stable and validates
crate packaging without publishing. Formatting and Clippy are currently
advisory by policy; the equality/hash/ordering follow-up passes strict Clippy.
See [maintenance](docs/maintenance.md), [releasing](docs/releasing.md), and
[the changelog](CHANGELOG.md).

## License
Licensed under either of Apache License, Version 2.0 or MIT license at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this crate by you, as 
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions. 