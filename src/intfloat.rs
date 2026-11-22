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
/// Division truncates coefficients before accounting for scale, and remainder
/// uses that division. Both can therefore depend on representation and give
/// incorrect decimal results; for example, `IntFloat::new(50, 1) %
/// IntFloat::new(2, 0)` yields zero instead of one. Arithmetic can overflow.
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
        IntFloat {
            base: self.base / rhs.base,
            pow: self.pow - rhs.pow,
        }
    }
}

impl Rem<Self> for IntFloat {
    type Output = IntFloat;

    // Remainder intentionally uses the existing truncating division formula.
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn rem(self, rhs: Self) -> IntFloat {
        self - self.div(rhs).mul(rhs)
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
        // Accuracy of conversion will be tested in respective conversion function
        let this = IntFloat::new(500, -2);
        let that = IntFloat::new(250000, -4);
        assert_eq!(that / this, this);

        let this = IntFloat::new(500, 2);
        let that = IntFloat::new(250000, 4);
        assert_eq!(that / this, this);
    }

    #[test]
    fn test_rem() {
        // Accuracy of conversion will be tested in respective conversion function
        let this = IntFloat::new(499, -2);
        let that = IntFloat::new(250000, -4);
        let such = IntFloat::new(1, -4);
        assert_eq!(that - (that / this) * this, such);
        assert_eq!(that % this, such);

        let this = IntFloat::new(499, 2);
        let that = IntFloat::new(250000, 4);
        let such = IntFloat::new(1, 4);
        assert_eq!(that - (that / this) * this, such);
        assert_eq!(that % this, such);

        assert_eq!(
            IntFloat::new(-7, 0) % IntFloat::new(3, 0),
            IntFloat::new(-1, 0)
        );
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
