#![allow(clippy::assign_op_pattern)]

use uint::construct_uint;

construct_uint! {
    pub struct U256(4);
}

construct_uint! {
    struct U512(8);
}

impl U256 {
    pub fn sqrt(self) -> U256 {
        if self.is_zero() {
            return U256::zero();
        }
        if self < U256::from(4) {
            return U256::from(1);
        }

        let mut x = self;
        // ceil(x / 2) without overflowing when x is U256::MAX.
        // The wrapping x + 1 form made sqrt(MAX) divide by zero.
        let mut y = (x >> 1) + (x & U256::one());

        while y < x {
            x = y;
            y = (x + self / x) >> 1;
        }

        x
    }

    /// Compute `(self * b) / denominator` with full 512-bit precision on the intermediate product.
    /// Returns `U256::zero()` if `denominator` is zero.
    /// Panics if the quotient exceeds `U256::max_value()`.
    pub fn mul_div(self, b: U256, denominator: U256) -> U256 {
        if denominator.is_zero() {
            return U256::zero();
        }

        let a_512 = U512::from(self.low_u128()) | (U512::from(self.high_u128()) << 128);
        let b_512 = U512::from(b.low_u128()) | (U512::from(b.high_u128()) << 128);
        let d_512 =
            U512::from(denominator.low_u128()) | (U512::from(denominator.high_u128()) << 128);

        let result = (a_512 * b_512) / d_512;
        assert!(
            (result >> 256).is_zero(),
            "kal-sc: mul_div quotient exceeds U256"
        );

        U256::from(result.low_u128()) | (U256::from((result >> 128).low_u128()) << 128)
    }

    /// Divide `self` by `b`, returning `U256::zero()` if `b` is zero.
    pub fn safe_div(self, b: U256) -> U256 {
        if b.is_zero() {
            return U256::zero();
        }
        self / b
    }

    /// Return the smaller of `self` and `other`.
    pub fn min(self, other: U256) -> U256 {
        if self < other {
            self
        } else {
            other
        }
    }

    /// Return the larger of `self` and `other`.
    pub fn max(self, other: U256) -> U256 {
        if self > other {
            self
        } else {
            other
        }
    }

    /// Calculate `self * numerator / base`.
    /// Uses 512-bit intermediate to avoid overflow.
    pub fn percent(self, numerator: u64, base: u64) -> U256 {
        self.mul_div(U256::from(numerator), U256::from(base))
    }

    fn high_u128(&self) -> u128 {
        let bytes = self.0;
        (bytes[2] as u128) | ((bytes[3] as u128) << 64)
    }
}

pub fn string_to_u256(input: String) -> U256 {
    U256::from_dec_str(input.as_str()).unwrap_or_default()
}

pub fn u256_to_string(value: U256) -> String {
    value.to_string()
}

pub fn is_valid_u256(input: String) -> bool {
    U256::from_dec_str(input.as_str()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::U256;

    #[test]
    fn sqrt_handles_small_and_perfect_square_inputs() {
        for (input, expected) in [
            (0u64, 0u64), (1, 1), (2, 1), (3, 1), (4, 2),
            (15, 3), (16, 4), (17, 4), (81, 9), (82, 9),
        ] {
            assert_eq!(U256::from(input).sqrt(), U256::from(expected));
        }
    }

    #[test]
    fn sqrt_handles_maximum_and_near_maximum_inputs() {
        let max = U256::max_value();
        let largest_root = (U256::one() << 128) - U256::one();
        let largest_square = largest_root * largest_root;
        for input in [max, max - U256::one(), largest_square] {
            assert_eq!(input.sqrt(), largest_root);
        }
        assert_eq!((largest_square - U256::one()).sqrt(), largest_root - U256::one());
    }

    #[test]
    fn sqrt_result_brackets_large_nonsquare() {
        let input = (U256::one() << 255) + U256::from(12345);
        let root = input.sqrt();
        assert!(root <= input / root);
        let next = root + U256::one();
        assert!(next > input / next);
    }

    #[test]
    fn mul_div_preserves_full_width_fitting_quotients() {
        let max = U256::max_value();
        assert_eq!(max.mul_div(max, max), max);
        assert_eq!(max.mul_div(U256::from(2), U256::from(2)), max);
        assert_eq!(
            U256::from(7).mul_div(U256::from(3), U256::from(2)),
            U256::from(10)
        );
    }

    #[test]
    fn mul_div_keeps_documented_zero_denominator_behavior() {
        assert_eq!(
            U256::max_value().mul_div(U256::max_value(), U256::zero()),
            U256::zero()
        );
        assert_eq!(
            U256::zero().mul_div(U256::max_value(), U256::one()),
            U256::zero()
        );
    }

    #[test]
    #[should_panic(expected = "mul_div quotient exceeds U256")]
    fn mul_div_rejects_overflowing_quotient() {
        U256::max_value().mul_div(U256::from(2), U256::one());
    }

    #[test]
    #[should_panic(expected = "mul_div quotient exceeds U256")]
    fn mul_div_rejects_exact_two_to_256_instead_of_returning_zero() {
        (U256::one() << 255).mul_div(U256::from(2), U256::one());
    }

    #[test]
    fn percent_keeps_fitting_results() {
        assert_eq!(U256::max_value().percent(100, 100), U256::max_value());
        assert_eq!(U256::from(101).percent(50, 100), U256::from(50));
    }

    #[test]
    #[should_panic(expected = "mul_div quotient exceeds U256")]
    fn percent_rejects_overflowing_quotient() {
        U256::max_value().percent(101, 100);
    }
}
