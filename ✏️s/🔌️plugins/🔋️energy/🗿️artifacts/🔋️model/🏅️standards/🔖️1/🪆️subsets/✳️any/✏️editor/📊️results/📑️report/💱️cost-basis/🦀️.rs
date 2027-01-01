//! 💱️ Exact currency and authored rate presence for Energy cost comparison.

/// 💰️ Rate order: electricity energy, demand, fixed, export; gas, district heat, district cooling, other fuel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CostBasis { currency: [u8; 16], currency_len: u8, rates: [Option<f64>; 8] }
impl CostBasis {
    /// ✅️ Admits bounded currency and explicitly present nonnegative finite rates, including free rates.
    pub fn new(currency: &str, rates: [Option<f64>; 8]) -> Option<Self> {
        if currency.len() > 16 || !rates.iter().flatten().all(|rate| rate.is_finite() && *rate >= 0.0) { return None; }
        let mut bytes=[0;16]; bytes[..currency.len()].copy_from_slice(currency.as_bytes());
        Some(Self { currency: bytes, currency_len: currency.len() as u8, rates })
    }
    /// 🏷️ The authored currency, which may be empty when none was chosen.
    pub fn currency(&self) -> &str { std::str::from_utf8(&self.currency[..self.currency_len as usize]).expect("currency is admitted UTF-8") }
    /// 📋️ The eight authored rates; `None` differs from an explicitly free `Some(0.0)`.
    pub fn rates(&self) -> &[Option<f64>; 8] { &self.rates }
    pub fn rate_is_present(&self, index: usize) -> bool { self.rates.get(index).is_some_and(Option::is_some) }
    /// ⚖️ Equal complete basis is required before amounts can be compared.
    pub fn compatible(&self, other: &Self) -> bool { !self.currency().is_empty() && self == other }
    fn currency_hex(&self) -> String {
        self.currency().as_bytes().iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// 🧬️ Encodes exact present rate bits with bounded space in a retained journal record.
    pub fn to_journal_text(&self) -> String {
        use std::fmt::Write as _;
        let mask = self.rates.iter().enumerate().fold(0_u8, |mask, (slot, rate)| mask | (u8::from(rate.is_some()) << slot));
        let mut text = format!("{}/{mask:02x}", self.currency_hex());
        for rate in self.rates.iter().flatten() {
            write!(&mut text, "{:016x}", rate.to_bits()).expect("write to string");
        }
        text
    }

    /// 🔍️ Checks the exact rate mask and reuses the cost comparison basis validation.
    pub fn from_journal_text(text: &str) -> Option<Self> {
        let (currency, values) = text.split_once('/')?;
        if !values.is_ascii() { return None; }
        let mask = u8::from_str_radix(values.get(..2)?, 16).ok()?;
        if values.len() != 2 + mask.count_ones() as usize * 16 { return None; }
        let mut offset = 2;
        let mut rates = [None; 8];
        for (slot, rate) in rates.iter_mut().enumerate() {
            if mask & (1 << slot) != 0 {
                *rate = Some(f64::from_bits(u64::from_str_radix(&values[offset..offset + 16], 16).ok()?));
                offset += 16;
            }
        }
        Self::new(&currency_from_hex(currency)?, rates)
    }

    /// 🧾️ Encodes the bounded currency as UTF-8 hex and eight explicit rate slots without locale formatting.
    pub fn to_text(&self) -> String {
        let currency = self.currency_hex();
        format!("{currency}/{}", self.rates.map(|rate| rate.map_or_else(|| "-".to_string(), |value| value.to_string())).join(","))
    }
    /// 📖️ Reads one exact bounded basis; malformed or nonfinite values are refused.
    pub fn from_text(text: &str) -> Option<Self> {
        if text.len() > 512 { return None; }
        let (currency, rates) = text.split_once('/')?;
        let currency = currency_from_hex(currency)?;
        let rates = rates.split(',').map(|rate| if rate == "-" { Some(None) } else { rate.parse::<f64>().ok().map(Some) }).collect::<Option<Vec<_>>>()?;
        Self::new(&currency, rates.try_into().ok()?)
    }
}

fn currency_from_hex(text: &str) -> Option<String> {
    if text.len() > 32 || text.len() % 2 != 0 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) { return None; }
    let bytes = text.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()).collect::<Option<Vec<_>>>()?;
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
