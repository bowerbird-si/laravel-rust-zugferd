use super::Builder;
use crate::Error;
use std::collections::BTreeMap;
/// Local decimal formatting configuration. Defaults to two places.
#[derive(Clone, Debug)]
pub struct Settings {
    /// Precision for monetary values.
    pub amount: u8,
    /// Precision for quantities.
    pub quantity: u8,
    /// Precision for percentages.
    pub percent: u8,
    /// Precision for measures.
    pub measure: u8,
    /// Decimal separator.
    pub decimal: String,
    /// Thousands separator.
    pub thousands: String,
    /// Per-field precision keyed by full CII path.
    pub places: BTreeMap<String, u8>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            amount: 2,
            quantity: 2,
            percent: 2,
            measure: 2,
            decimal: ".".into(),
            thousands: String::new(),
            places: BTreeMap::new(),
        }
    }
}
impl Settings {
    /// Override gross and net unit prices together.
    pub fn set_unit_amount_decimals(&mut self, n: u8) {
        for k in ["Gross", "Net"] {
            self.places.insert(format!("/rsm:CrossIndustryInvoice/rsm:SupplyChainTradeTransaction/ram:IncludedSupplyChainTradeLineItem/ram:SpecifiedLineTradeAgreement/ram:{k}PriceProductTradePrice/ram:ChargeAmount"),n);
        }
    }
    pub(super) fn number(&self, path: &str, v: &str) -> Result<String, Error> {
        let mut key = String::from("/rsm:CrossIndustryInvoice");
        for p in path.split('/') {
            key.push('/');
            key.push_str(&p.trim_start_matches('+')[2..]);
        }
        let n = self
            .places
            .get(&key)
            .copied()
            .unwrap_or(if path.ends_with("Quantity") {
                self.quantity
            } else if path.ends_with("Measure") {
                self.measure
            } else if path.ends_with("Percent") {
                self.percent
            } else {
                self.amount
            });
        if n > 12
            || self.decimal.len() > 4
            || self.thousands.len() > 4
            || self
                .decimal
                .chars()
                .chain(self.thousands.chars())
                .any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
        {
            return Err(Error::InvalidDecimal);
        }
        let x = crate::decimal::places(v, n.into())?;
        let mut out = String::new();
        let x = if let Some(rest) = x.strip_prefix('-') {
            out.push('-');
            rest
        } else {
            &x
        };
        let (whole, fraction) = x.split_once('.').unwrap_or((x, ""));
        for (i, c) in whole.char_indices() {
            if i > 0 && (whole.len() - i).is_multiple_of(3) {
                out.push_str(&self.thousands)
            }
            out.push(c)
        }
        if n > 0 {
            out.push_str(&self.decimal);
            out.push_str(fraction)
        }
        Ok(out)
    }
}
impl Builder {
    /// Apply local settings to subsequent fields.
    pub fn with_settings(&mut self, s: Settings) -> &mut Self {
        self.settings = Some(s);
        self
    }
}
