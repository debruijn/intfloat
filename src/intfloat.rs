use num_traits::{Num, One, Pow, ToPrimitive, Zero};
use std::cmp::Ordering;
use std::fmt;
use std::fmt::{Debug, Display, Formatter};
use std::hash::{Hash, Hasher};
use std::num::ParseIntError;
use std::ops::{Add, AddAssign, Div, Mul, Rem, Sub, SubAssign};
use std::str::FromStr;

#[derive(Clone, Copy, Eq, Default, Debug)]
/// Simplified alternative to rust_decimal::Decimal to that allows hashing. Standard
/// library floats can't be hashed which is needed when using (for example) HashMaps.
/// The number is converted to a x 10^-b, with a and b being integers (and thus Hashable).
///
/// Note that when accuracy is important, rust_decimal::Decimal is a safer alternative. But when
/// speed is needed, this implementation is faster.
///
/// Equality, hashing, and ordering use the numeric value, so different decimal
/// scales representing the same number compare equal and hash identically.
///
/// Division rounds to nine decimal places by default. Use
/// [`IntFloat::div_with_precision`] to select another precision; halfway cases
/// round away from zero. Remainder uses a quotient truncated toward zero, so
/// its sign follows the dividend. Division can panic if its rounded result
/// does not fit in the stored integer. Arithmetic can overflow.
///
/// # Examples
///
/// ```
/// use intfloat::IntFloat;
/// let a = IntFloat::from(10 as f32, 0);
/// let b = IntFloat::from(5.2, 0);
/// assert_eq!(a, b+b);
///
/// let c = IntFloat::from(5.2, 1);
/// assert_ne!(b, c);
/// ```
pub struct IntFloat {
    base: isize,
    pow: isize,
}

impl IntFloat {
    fn normalized_parts(&self) -> (isize, i128) {
        let mut base = self.base;
        if base == 0 {
            return (0, 0);
        }
        // Normalization can move the exponent below isize::MIN.
        let mut pow = self.pow as i128;
        while base % 10 == 0 {
            base /= 10;
            pow -= 1;
        }
        (base, pow)
    }

    pub fn new(base: isize, pow: isize) -> Self {
        IntFloat { base, pow }
    }

    /// Divide using the requested number of decimal places, rounding to
    /// nearest with halfway cases away from zero.
    ///
    /// The result is represented with `decimal_places` as its exponent.
    /// Panics if the divisor is zero, the precision cannot be represented, or
    /// the rounded coefficient does not fit in `isize`.
    pub fn div_with_precision(self, rhs: Self, decimal_places: u32) -> Self {
        let result_pow =
            isize::try_from(decimal_places).expect("division precision exceeds IntFloat scale");
        assert_ne!(rhs.base, 0, "division by zero");

        let (left_base, left_pow) = self.normalized_parts();
        let (right_base, right_pow) = rhs.normalized_parts();
        if left_base == 0 {
            return IntFloat::new(0, result_pow);
        }

        let numerator = left_base.unsigned_abs() as u128;
        let denominator = right_base.unsigned_abs() as u128;
        let decimal_shift = right_pow - left_pow + decimal_places as i128;

        let (mut quotient, remainder, rounding_denominator) = if decimal_shift >= 0 {
            assert!(
                decimal_shift <= 37,
                "division result exceeds IntFloat range"
            );
            let mut quotient = numerator / denominator;
            let mut remainder = numerator % denominator;
            for _ in 0..decimal_shift {
                let scaled_remainder = remainder * 10;
                quotient = quotient
                    .checked_mul(10)
                    .and_then(|value| value.checked_add(scaled_remainder / denominator))
                    .expect("division result exceeds IntFloat range");
                remainder = scaled_remainder % denominator;
            }
            (quotient, remainder, denominator)
        } else {
            let places = -decimal_shift;
            if places >= 20 {
                (0, 0, 1)
            } else {
                let scaled_denominator = denominator * 10_u128.pow(places as u32);
                (
                    numerator / scaled_denominator,
                    numerator % scaled_denominator,
                    scaled_denominator,
                )
            }
        };

        if remainder * 2 >= rounding_denominator {
            quotient = quotient
                .checked_add(1)
                .expect("division result exceeds IntFloat range");
        }

        let negative = (left_base < 0) != (right_base < 0);
        let max_magnitude = if negative {
            isize::MAX as u128 + 1
        } else {
            isize::MAX as u128
        };
        assert!(
            quotient <= max_magnitude,
            "division result exceeds IntFloat range"
        );
        let signed_quotient = if negative {
            -(quotient as i128)
        } else {
            quotient as i128
        };
        IntFloat::new(
            isize::try_from(signed_quotient).expect("division result exceeds IntFloat range"),
            result_pow,
        )
    }

    pub fn from(float: f32, decimals: isize) -> Self {
        IntFloat {
            base: (float as f64 * isize::pow(10, decimals as u32) as f64).round() as isize,
            pow: decimals,
        }
    }

    pub fn print(self) -> String {
        if self.pow >= 1 {
            format!(
                "{n:.p$}",
                n = self.to_f32().unwrap(),
                p = self.pow.max(0) as usize
            )
        } else {
            self.to_i64().unwrap().to_string()
        }
    }
}

impl Display for IntFloat {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.print())
    }
}

impl Add<Self> for IntFloat {
    type Output = IntFloat;

    fn add(self, rhs: Self) -> IntFloat {
        if rhs.pow > self.pow {
            IntFloat {
                base: self.base * isize::pow(10, (rhs.pow - self.pow) as u32) + rhs.base,
                pow: rhs.pow,
            }
        } else {
            IntFloat {
                base: rhs.base * isize::pow(10, (self.pow - rhs.pow) as u32) + self.base,
                pow: self.pow,
            }
        }
    }
}

impl Add<IntFloat> for &mut IntFloat {
    type Output = IntFloat;

    fn add(self, rhs: IntFloat) -> IntFloat {
        *self + rhs
    }
}

impl AddAssign for IntFloat {
    fn add_assign(&mut self, rhs: Self) {
        let new = *self + rhs;
        self.pow = new.pow;
        self.base = new.base;
    }
}

impl Zero for IntFloat {
    fn zero() -> Self {
        IntFloat { base: 0, pow: 0 }
    }

    fn is_zero(&self) -> bool {
        self.base == 0
    }
}

impl Mul<Self> for IntFloat {
    type Output = IntFloat;

    fn mul(self, rhs: Self) -> IntFloat {
        IntFloat {
            base: self.base * rhs.base,
            pow: self.pow + rhs.pow,
        }
    }
}

impl One for IntFloat {
    fn one() -> Self {
        IntFloat { base: 1, pow: 0 }
    }
}

impl Sub<Self> for IntFloat {
    type Output = IntFloat;

    fn sub(self, rhs: Self) -> IntFloat {
        let new_rhs = IntFloat {
            base: -rhs.base,
            pow: rhs.pow,
        };
        self.add(new_rhs)
    }
}

impl SubAssign for IntFloat {
    fn sub_assign(&mut self, rhs: Self) {
        let new = *self - rhs;
        self.pow = new.pow;
        self.base = new.base;
    }
}

impl Div<Self> for IntFloat {
    type Output = IntFloat;

    fn div(self, rhs: Self) -> IntFloat {
        self.div_with_precision(rhs, 9)
    }
}

impl Rem<Self> for IntFloat {
    type Output = IntFloat;

    fn rem(self, rhs: Self) -> IntFloat {
        assert_ne!(rhs.base, 0, "remainder by zero");
        let result_pow = self.pow.max(rhs.pow);
        let left_magnitude = self.base.unsigned_abs() as u128;
        let right_magnitude = rhs.base.unsigned_abs() as u128;

        let remainder = if self.pow >= rhs.pow {
            let places = (self.pow as i128 - rhs.pow as i128) as u128;
            if places >= 19 {
                left_magnitude
            } else {
                let scaled_divisor = right_magnitude * 10_u128.pow(places as u32);
                left_magnitude % scaled_divisor
            }
        } else if right_magnitude == 1 {
            0
        } else {
            let mut exponent = (rhs.pow as i128 - self.pow as i128) as u128;
            let modulus = right_magnitude;
            let mut factor = 10 % modulus;
            let mut scaled_ten = 1 % modulus;
            while exponent > 0 {
                if exponent & 1 == 1 {
                    scaled_ten = (scaled_ten * factor) % modulus;
                }
                factor = (factor * factor) % modulus;
                exponent >>= 1;
            }
            (left_magnitude * scaled_ten) % modulus
        };

        let signed_remainder = if self.base < 0 {
            -(remainder as i128)
        } else {
            remainder as i128
        };
        IntFloat::new(
            isize::try_from(signed_remainder).expect("remainder exceeds IntFloat range"),
            result_pow,
        )
    }
}

impl Num for IntFloat {
    type FromStrRadixErr = ParseIntError;

    fn from_str_radix(str: &str, radix: u32) -> Result<IntFloat, ParseIntError> {
        let this_base = isize::from_str_radix(str, radix)?;
        Ok(IntFloat {
            base: this_base,
            pow: 0,
        })
    }
}

impl ToPrimitive for IntFloat {
    fn to_i64(&self) -> Option<i64> {
        Option::from((self.base as f64 * 10_f64.pow(-self.pow as f64)) as i64)
    }

    fn to_u64(&self) -> Option<u64> {
        Option::from((self.base as f64 * 10_f64.pow(-self.pow as f64)) as u64)
    }

    fn to_f32(&self) -> Option<f32> {
        Option::from(
            f32::from_str(
                format!(
                    "{n:.p$}",
                    n = self.base as f32 * 10_f32.pow(-self.pow as f32),
                    p = self.pow.max(0) as usize
                )
                .as_str(),
            )
            .unwrap(),
        )

        // Old:  Option::from(self.base as f32 * 10_f32.pow(-self.pow as f32))
    }

    fn to_f64(&self) -> Option<f64> {
        Option::from(self.base as f64 * 10_f64.pow(-self.pow as f64))
    }
}

impl std::iter::Sum for IntFloat {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        let mut this = IntFloat::zero();
        for i in iter {
            this += i;
        }
        this
    }
}

impl PartialEq for IntFloat {
    fn eq(&self, other: &Self) -> bool {
        self.normalized_parts() == other.normalized_parts()
    }
}

impl Hash for IntFloat {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.normalized_parts().hash(state);
    }
}

impl PartialOrd for IntFloat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let (left_base, left_pow) = self.normalized_parts();
        let (right_base, right_pow) = other.normalized_parts();
        let sign_order = left_base.signum().cmp(&right_base.signum());
        if sign_order != Ordering::Equal || left_base == 0 {
            return Some(sign_order);
        }

        let left = left_base.unsigned_abs() as u128;
        let right = right_base.unsigned_abs() as u128;
        let left_digits = left.ilog10() + 1;
        let right_digits = right.ilog10() + 1;
        let magnitude_order =
            (left_digits as i128 - left_pow).cmp(&(right_digits as i128 - right_pow));
        let order = magnitude_order.then_with(|| {
            // Equal magnitudes need at most the digit width of an isize.
            let digits = left_digits.max(right_digits);
            (left * 10_u128.pow(digits - left_digits))
                .cmp(&(right * 10_u128.pow(digits - right_digits)))
        });
        Some(if left_base < 0 {
            order.reverse()
        } else {
            order
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{hash_map::DefaultHasher, HashMap, HashSet};

    fn hash(value: IntFloat) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn test_sum_empty() {
        assert_eq!(
            std::iter::empty::<IntFloat>().sum::<IntFloat>(),
            IntFloat::zero()
        );
    }

    #[test]
    fn test_sum_singleton() {
        for value in [
            IntFloat::zero(),
            IntFloat::new(2, 0),
            IntFloat::new(-25, 1),
            IntFloat::new(3, -2),
        ] {
            assert_eq!(std::iter::once(value).sum::<IntFloat>(), value);
        }
    }

    #[test]
    fn test_sum_mixed_scales() {
        let values = [
            IntFloat::new(2, -1),
            IntFloat::new(125, 2),
            IntFloat::new(-5, 1),
            IntFloat::zero(),
        ];
        let expected = IntFloat::new(2075, 2);
        assert_eq!(values.into_iter().sum::<IntFloat>(), expected);
        assert_eq!(values.into_iter().rev().sum::<IntFloat>(), expected);
    }

    #[test]
    fn test_sum_cancellation() {
        let values = [IntFloat::new(25, 1), IntFloat::new(-250, 2)];
        assert_eq!(values.into_iter().sum::<IntFloat>(), IntFloat::zero());
    }

    #[test]
    fn test_equal_scales_hash_identically() {
        for base in [-5, 0, 5] {
            let values = [
                IntFloat::new(base, -2),
                IntFloat::new(base * 10, -1),
                IntFloat::new(base * 100, 0),
            ];
            let mut map = HashMap::new();
            map.insert(values[0], "found");
            let mut set = HashSet::new();
            for value in values {
                assert_eq!(value, values[0]);
                assert_eq!(hash(value), hash(values[0]));
                assert_eq!(map.get(&value), Some(&"found"));
                set.insert(value);
            }
            assert_eq!(set.len(), 1);
        }
    }

    #[test]
    fn test_numeric_ordering() {
        use std::cmp::Ordering::{Equal, Greater, Less};

        assert_eq!(
            IntFloat::new(20, 1).partial_cmp(&IntFloat::new(3, 0)),
            Some(Less)
        );
        assert_eq!(
            IntFloat::new(-20, 1).partial_cmp(&IntFloat::new(-3, 0)),
            Some(Greater)
        );
        assert_eq!(
            IntFloat::new(100, 2).partial_cmp(&IntFloat::new(1, 0)),
            Some(Equal)
        );
    }

    #[test]
    fn test_extreme_exponents() {
        let pairs = [
            (IntFloat::new(0, isize::MIN), IntFloat::new(0, isize::MAX)),
            (
                IntFloat::new(10, isize::MIN),
                IntFloat::new(100, isize::MIN + 1),
            ),
            (
                IntFloat::new(-10, isize::MIN),
                IntFloat::new(-100, isize::MIN + 1),
            ),
        ];
        for (left, right) in pairs {
            assert_eq!(left, right);
            assert_eq!(hash(left), hash(right));
            assert_eq!(left.partial_cmp(&right), Some(std::cmp::Ordering::Equal));
        }

        let tiny = IntFloat::new(1, isize::MAX);
        let huge = IntFloat::new(1, isize::MIN);
        assert_ne!(tiny, huge);
        assert!(tiny < huge);
        assert!(IntFloat::new(isize::MIN, isize::MIN) < huge);
        assert!(IntFloat::new(isize::MAX, isize::MAX) < huge);
    }

    #[test]
    fn test_comparisons_against_scaled_integer_model() {
        let bases = [
            isize::MIN,
            isize::MIN + 1,
            -100,
            -10,
            -1,
            0,
            1,
            10,
            100,
            isize::MAX,
        ];
        for left_base in bases {
            for right_base in bases {
                for left_pow in -3..=3 {
                    for right_pow in -3..=3 {
                        let left = IntFloat::new(left_base, left_pow);
                        let right = IntFloat::new(right_base, right_pow);
                        let left_scaled = left_base as i128 * 10_i128.pow((3 - left_pow) as u32);
                        let right_scaled = right_base as i128 * 10_i128.pow((3 - right_pow) as u32);
                        assert_eq!(left == right, left_scaled == right_scaled);
                        assert_eq!(
                            left.partial_cmp(&right),
                            Some(left_scaled.cmp(&right_scaled))
                        );
                        if left == right {
                            assert_eq!(hash(left), hash(right));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_new() {
        let this = IntFloat::new(534, 2);
        assert_eq!(this.base, 534);
        assert_eq!(this.pow, 2);
    }

    #[test]
    fn test_from() {
        let this = IntFloat::from(5.34, 2);
        let that = IntFloat::new(534, 2);
        assert_eq!(this, that);

        let this = IntFloat::from(5.34234, 2);
        assert_eq!(this, that);
    }

    #[test]
    fn test_print() {
        // Accuracy of conversion will be tested in respective conversion function
        let this = IntFloat::new(534, 2);
        assert!(this.print().contains('.'));
        let this = IntFloat::new(534, 0);
        assert!(!this.print().contains('.'));
        let this = IntFloat::new(534, -2);
        assert!(!this.print().contains('.'));
    }

    #[test]
    fn test_add() {
        // Accuracy of conversion will be tested in respective conversion function
        let this = IntFloat::new(534, -2);
        let that = IntFloat::new(1068, -2);
        assert_eq!(this + this, that);

        let this = IntFloat::new(534, -2);
        let that = IntFloat::new(1068, -2);
        assert_eq!(this + this, that);

        let this = IntFloat::new(534, 0);
        let this_too = IntFloat::new(100, 2);
        let that = IntFloat::new(53500, 2);
        assert_eq!(this + this_too, that);
    }

    #[test]
    fn test_add_assign() {
        // Accuracy of conversion will be tested in respective conversion function
        let mut this = IntFloat::new(534, -2);
        this += this;
        let that = IntFloat::new(1068, -2);
        assert_eq!(this, that);
    }

    #[test]
    fn test_sub() {
        // Accuracy of conversion will be tested in respective conversion function
        let this = IntFloat::new(534, -2);
        let that = IntFloat::new(1068, -2);
        assert_eq!(that - this, this);

        let this = IntFloat::new(534, -2);
        let that = IntFloat::new(1068, -2);
        assert_eq!(that - this, this);

        let this = IntFloat::new(534, 0);
        let this_too = IntFloat::new(100, 2);
        let that = IntFloat::new(53500, 2);
        assert_eq!(that - this, this_too);
    }

    #[test]
    fn test_sub_assign() {
        // Accuracy of conversion will be tested in respective conversion function
        let this = IntFloat::new(534, -2);
        let mut that = IntFloat::new(1068, -2);
        that -= this;
        assert_eq!(this, that);
    }

    #[test]
    fn test_mul() {
        // Accuracy of conversion will be tested in respective conversion function
        let this = IntFloat::new(500, -2);
        let that = IntFloat::new(250000, -4);
        assert_eq!(this * this, that);

        let this = IntFloat::new(500, 2);
        let that = IntFloat::new(250000, 4);
        assert_eq!(this * this, that);
    }

    #[test]
    fn test_div() {
        let this = IntFloat::new(500, -2);
        let that = IntFloat::new(250000, -4);
        assert_eq!(that / this, this);

        let this = IntFloat::new(500, 2);
        let that = IntFloat::new(250000, 4);
        assert_eq!(that / this, this);

        assert_eq!(
            IntFloat::new(5, 0) / IntFloat::new(2, 0),
            IntFloat::new(2_500_000_000, 9)
        );
        assert_eq!(
            IntFloat::new(50, 1) / IntFloat::new(2, 0),
            IntFloat::new(2_500_000_000, 9)
        );
        assert_eq!(
            IntFloat::new(1, 0).div_with_precision(IntFloat::new(3, 0), 9),
            IntFloat::new(333_333_333, 9)
        );
        assert_eq!(
            IntFloat::new(1, 0).div_with_precision(IntFloat::new(8, 0), 2),
            IntFloat::new(13, 2)
        );
        assert_eq!(
            IntFloat::new(-1, 0).div_with_precision(IntFloat::new(8, 0), 2),
            IntFloat::new(-13, 2)
        );
        assert_eq!(
            IntFloat::new(1, 0).div_with_precision(IntFloat::new(2, 0), 0),
            IntFloat::one()
        );
        assert_eq!(
            IntFloat::new(-1, 0).div_with_precision(IntFloat::new(2, 0), 0),
            IntFloat::new(-1, 0)
        );
        assert_eq!(
            IntFloat::new(15, 1).div_with_precision(IntFloat::new(10, 1), 0),
            IntFloat::new(2, 0)
        );
        assert_eq!(
            IntFloat::new(-15, 1).div_with_precision(IntFloat::new(10, 1), 0),
            IntFloat::new(-2, 0)
        );
        assert_eq!(
            IntFloat::new(1, isize::MAX) / IntFloat::new(1, isize::MIN),
            IntFloat::new(0, 9)
        );
    }

    #[test]
    fn test_rem() {
        let this = IntFloat::new(499, -2);
        let that = IntFloat::new(250000, -4);
        let such = IntFloat::new(1, -4);
        assert_eq!(that % this, such);

        let this = IntFloat::new(499, 2);
        let that = IntFloat::new(250000, 4);
        assert_eq!(that % this, IntFloat::new(5, 2));
        assert_eq!(
            IntFloat::new(50, 1) % IntFloat::new(2, 0),
            IntFloat::new(1, 0)
        );

        assert_eq!(
            IntFloat::new(-7, 0) % IntFloat::new(3, 0),
            IntFloat::new(-1, 0)
        );
        assert_eq!(
            IntFloat::new(7, 0) % IntFloat::new(-3, 0),
            IntFloat::new(1, 0)
        );
        assert_eq!(
            IntFloat::new(-50, 1) % IntFloat::new(2, 0),
            IntFloat::new(-1, 0)
        );
        assert_eq!(
            IntFloat::new(1, isize::MAX) % IntFloat::new(1, isize::MIN),
            IntFloat::new(1, isize::MAX)
        );
        assert_eq!(
            IntFloat::new(1, isize::MIN) % IntFloat::new(1, isize::MAX),
            IntFloat::zero()
        );
    }

    #[test]
    fn test_division_and_remainder_against_scaled_integer_model() {
        for left_base in -10..=10 {
            for right_base in -10..=10 {
                if right_base == 0 {
                    continue;
                }
                for left_pow in -2..=2 {
                    for right_pow in -2..=2 {
                        let left = IntFloat::new(left_base, left_pow);
                        let right = IntFloat::new(right_base, right_pow);

                        let shift = right_pow - left_pow + 9;
                        let numerator = left_base as i128 * 10_i128.pow(shift as u32);
                        let denominator = right_base as i128;
                        let mut expected_quotient = numerator / denominator;
                        let remainder = numerator % denominator;
                        if remainder.abs() * 2 >= denominator.abs() {
                            expected_quotient += if (numerator < 0) != (denominator < 0) {
                                -1
                            } else {
                                1
                            };
                        }
                        assert_eq!(left / right, IntFloat::new(expected_quotient as isize, 9));

                        let result_pow = left_pow.max(right_pow);
                        let scaled_left =
                            left_base as i128 * 10_i128.pow((result_pow - left_pow) as u32);
                        let scaled_right =
                            right_base as i128 * 10_i128.pow((result_pow - right_pow) as u32);
                        assert_eq!(
                            left % right,
                            IntFloat::new((scaled_left % scaled_right) as isize, result_pow)
                        );
                    }
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "division by zero")]
    fn test_div_by_zero_panics() {
        let _ = IntFloat::one() / IntFloat::zero();
    }

    #[test]
    #[should_panic(expected = "remainder by zero")]
    fn test_rem_by_zero_panics() {
        let _ = IntFloat::one() % IntFloat::zero();
    }

    #[test]
    #[should_panic(expected = "division result exceeds IntFloat range")]
    fn test_division_overflow_panics() {
        let _ = IntFloat::new(isize::MAX, 0).div_with_precision(IntFloat::one(), 1);
    }

    #[test]
    fn test_from_str_radix() {
        assert_eq!(
            IntFloat::from_str_radix("ff", 16),
            Ok(IntFloat::new(255, 0))
        );
        for input in ["", "invalid", "9999999999999999999999999999999999999999"] {
            let actual = IntFloat::from_str_radix(input, 10).unwrap_err();
            let expected = input.parse::<isize>().unwrap_err();
            assert_eq!(actual.kind(), expected.kind());
        }
    }

    #[test]
    fn test_to_int() {
        let this = IntFloat::new(499, -2);
        assert_eq!(this.to_i64().unwrap(), 49900);
        assert_eq!(this.to_u64().unwrap(), 49900);

        let this = IntFloat::new(499, 2);
        assert_eq!(this.to_i64().unwrap(), 4);
        assert_eq!(this.to_u64().unwrap(), 4);
    }

    #[test]
    fn test_to_float() {
        let this = IntFloat::new(499, -2);
        assert_eq!(this.to_f32().unwrap(), 49900.0);
        assert_eq!(this.to_f64().unwrap(), 49900.0);

        let this = IntFloat::new(499, 2);
        assert_eq!(this.to_f32().unwrap(), 4.99);
        assert_eq!(this.to_f64().unwrap(), 4.99);
    }

    #[test]
    fn test_partial_eq() {
        let this = IntFloat::new(50000, 2);
        let that = IntFloat::new(500, 0);
        let such = IntFloat::new(5, -2);
        assert_eq!(this, that);
        assert_eq!(such, that);
    }

    #[test]
    fn test_round() {
        let this: f32 = 0.1;
        let that = IntFloat::from(0.1, 8);
        println!("{} {}", that.base, that.pow);
        println!(
            "{}, {}, {}, {}, {}, {}",
            this,
            that,
            that.to_f32().unwrap(),
            that.to_f64().unwrap(),
            that.to_i64().unwrap(),
            that.to_u64().unwrap()
        );
        assert_eq!(this, that.to_f32().unwrap());
    }
}
