//! Shares from exact fractions to what a label shows: percent with one decimal.

use rust_decimal::Decimal;

/// Digits of a share of 1 that is shown in percent with one decimal.
const SHOWN: u32 = 3;
/// 100 % in the unit shown.
const HUNDRED: i128 = 1000;

/// `n × 10^digits / d` and the remainder, digit by digit where the product would not fit. `n` may be up to 100 `d`.
fn divide(n: i128, d: i128, digits: u32) -> (i128, i128) {
    if let Some(n) = n.checked_mul(10_i128.pow(digits)) {
        return (n / d, n % d);
    }
    (0..digits).fold((n / d, n % d), |(quotient, rest), _| (quotient * 10 + rest * 10 / d, rest * 10 % d))
}

/// `n / d`, commercially rounded (half up) to `decimals`, as an integer of that unit. Neither is negative.
pub(crate) fn round(n: i128, d: i128, decimals: u32) -> i128 {
    let (quotient, rest) = divide(n, d, decimals);
    quotient + i128::from(rest * 2 >= d)
}

/// `part` of `whole`, commercially rounded to the unit shown.
pub(crate) fn shown(part: i128, whole: i128) -> i128 {
    round(part, whole, SHOWN)
}

/// A share in the unit shown, in %.
pub(crate) fn percent(shown: i128) -> Decimal {
    decimal(shown, SHOWN - 2)
}

pub(crate) fn decimal(value: i128, decimals: u32) -> Decimal {
    Decimal::try_from_i128_with_scale(value, decimals).unwrap_or_default()
}

/// The parts of `whole` in the unit shown, adding up to exactly 100 %.
///
/// Commercial rounding first. If that misses 100 %, every part is rounded down and the units left go to the
/// largest remainders. The part at `fixed` is always the commercially rounded one.
pub(crate) fn close(parts: &[i128], whole: i128, fixed: Option<usize>) -> Vec<i128> {
    let mut shown: Vec<i128> = parts.iter().map(|&n| self::shown(n, whole)).collect();
    if shown.iter().sum::<i128>() == HUNDRED {
        return shown;
    }
    let mut remainders = Vec::with_capacity(parts.len());
    for (i, &n) in parts.iter().enumerate() {
        if Some(i) != fixed {
            let (down, remainder) = divide(n, whole, SHOWN);
            shown[i] = down;
            remainders.push((remainder, i));
        }
    }
    // Largest remainder first; equal ones in the order of the label.
    remainders.sort_by_key(|&(remainder, i)| (std::cmp::Reverse(remainder), i));
    let left = HUNDRED - shown.iter().sum::<i128>();
    for (_, (_, i)) in (0..left).zip(remainders) {
        shown[i] += 1;
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commercial_rounding() {
        assert_eq!(round(5, 1000, 2), 1);
        assert_eq!(round(4999, 1_000_000, 2), 0);
        assert_eq!(round(2, 3, 0), 1);
        assert_eq!(round(0, 7, 4), 0);
    }

    #[test]
    fn a_product_that_does_not_fit_is_divided_digit_by_digit() {
        let d = 3 * 10_i128.pow(36);
        assert_eq!(divide(10_i128.pow(36), d, 26), (33_333_333_333_333_333_333_333_333, 10_i128.pow(36)));
        assert_eq!(round(2 * 10_i128.pow(36), d, 3), 667);
    }

    #[test]
    fn a_missing_unit_goes_to_the_largest_remainder() {
        // 33.33… each: 33.3 × 3 = 99.9.
        assert_eq!(close(&[1, 1, 1], 3, None), [334, 333, 333]);
        // 1.25 four times and 95: 1.3 × 4 + 95 = 100.2.
        assert_eq!(close(&[125, 125, 125, 125, 9500], 10_000, None), [13, 13, 12, 12, 950]);
    }

    #[test]
    fn the_fixed_share_keeps_its_rounding() {
        // 24.97, 24.97 and 50.06: 25.0 + 25.0 + 50.1 = 100.1. Without the rule, 50.06 would give way.
        assert_eq!(close(&[2497, 2497, 5006], 10_000, Some(2)), [250, 249, 501]);
        assert_eq!(close(&[2497, 2497, 5006], 10_000, None), [250, 250, 500]);
    }
}
