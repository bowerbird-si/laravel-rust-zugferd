//! Decimal formatting for amounts, quantities and rates.
use crate::Error;

/// Apply the two decimal places used by ZugferdSettings by default.
/// Rounds the supplied digits half away from zero without converting to a float.
///
/// ```
/// assert_eq!(laravel_rust_zugferd::format_decimal("1.005").ok().as_deref(), Some("1.01"));
/// ```
pub fn format_decimal(value: &str) -> Result<String, Error> {
    places(value, 2)
}
pub(crate) fn places(value: &str, n: usize) -> Result<String, Error> {
    let value = value.trim_matches([' ', '\t', '\n', '\r']);
    if value.len() > crate::DEFAULT_MAX_XML_BYTES {
        return Err(Error::InvalidDecimal);
    }
    let negative = value.starts_with('-');
    let value = value.strip_prefix(['+', '-']).unwrap_or(value);
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if (whole.is_empty() && fraction.is_empty())
        || !whole.bytes().chain(fraction.bytes()).all(|b| b.is_ascii_digit())
    {
        return Err(Error::InvalidDecimal);
    }
    let whole = whole.trim_start_matches('0');
    let mut digits = Vec::with_capacity(whole.len() + 4);
    digits.push(b'0');
    if whole.is_empty() {
        digits.push(b'0')
    } else {
        digits.extend_from_slice(whole.as_bytes())
    }
    let mut decimals = fraction.bytes();
    for _ in 0..n {
        digits.push(decimals.next().unwrap_or(b'0'));
    }
    if decimals.next().is_some_and(|b| b >= b'5') {
        for d in digits.iter_mut().rev() {
            if *d != b'9' {
                *d += 1;
                break;
            }
            *d = b'0'
        }
    }
    let mut result = String::with_capacity(digits.len() + 2);
    if negative && digits.iter().any(|d| *d != b'0') {
        result.push('-')
    }
    for (i, d) in digits.iter().enumerate() {
        if i == 0 && *d == b'0' {
            continue;
        }
        if i == digits.len() - n {
            result.push('.')
        }
        result.push(char::from(*d))
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounding() {
        for (input, want) in [
            ("-.005", "-0.01"),
            ("-0.004", "0.00"),
            ("+001.", "1.00"),
            ("999.999", "1000.00"),
            (" 1.005 ", "1.01"),
            ("0.125", "0.13"),
            ("12", "12.00"),
        ] {
            assert_eq!(format_decimal(input).ok().as_deref(), Some(want));
        }
        for input in ["", "+", ".", "0..", "1e3", "\0", "０"] {
            assert!(format_decimal(input).is_err())
        }
    }
}
