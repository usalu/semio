//! 📏️ The length units a user reads and types: one factor table in CSS pixels (96 per inch), display text per locale and
//! the typed arithmetic of numeric fields. Twin of `🟦️.ts`.

/// 🧾️ The units in menu order with the CSS pixels of one of each.
pub const UNITS: [(&str, f64); 6] = [("px", 1.0), ("mm", 96.0 / 25.4), ("cm", 96.0 / 2.54), ("in", 96.0), ("pt", 96.0 / 72.0), ("pc", 16.0)];
const DECIMALS: [u32; 6] = [2, 2, 3, 4, 2, 3];
const LENGTH: usize = 64;
/// 🧱️ The largest magnitude, in the shown unit, that has a display text.
pub const SHOWN_MAXIMUM: f64 = 1e9;

/// ⚖️ CSS pixels per `unit`.
pub fn unit_factor(unit: &str) -> Option<f64> {
    UNITS.iter().find(|(name, _)| *name == unit).map(|(_, factor)| *factor)
}

/// 🔢️ `value` with at most `decimals` places, halves away from zero, no trailing zeros, the decimal comma for `de`;
/// `None` above [`SHOWN_MAXIMUM`].
pub fn format_number(value: f64, decimals: u32, locale: &str) -> Option<String> {
    if !value.is_finite() || value.abs() > SHOWN_MAXIMUM || decimals > 6 {
        return None;
    }
    let power = 10_u64.pow(decimals);
    let scaled = (value.abs() * power as f64 + 0.5).floor() as u64;
    let mut text = String::new();
    if value < 0.0 && scaled != 0 {
        text.push('-');
    }
    text.push_str(&(scaled / power).to_string());
    if scaled % power != 0 {
        let fraction = format!("{:0width$}", scaled % power, width = decimals as usize);
        text.push(if locale == "de" { ',' } else { '.' });
        text.push_str(fraction.trim_end_matches('0'));
    }
    Some(text)
}

/// 🏷️ The display text of a length of `pixels` in `unit`, such as `10,5 mm`.
pub fn format_length(pixels: f64, unit: &str, locale: &str) -> Option<String> {
    let index = UNITS.iter().position(|(name, _)| *name == unit)?;
    Some(format!("{} {unit}", format_number(pixels / UNITS[index].1, DECIMALS[index], locale)?))
}

struct Expression<'a> {
    text: &'a [u8],
    at: usize,
    current: f64,
    unit: Option<f64>,
}

impl Expression<'_> {
    fn peek(&mut self) -> Option<u8> {
        while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
        self.text.get(self.at).copied()
    }

    fn take(&mut self, expected: &[u8]) -> Option<u8> {
        let next = self.peek().filter(|next| expected.contains(next))?;
        self.at += 1;
        Some(next)
    }

    fn sum(&mut self, first: Option<f64>) -> Option<f64> {
        let mut value = self.product(first)?;
        while let Some(operator) = self.take(b"+-") {
            let next = self.product(None)?;
            value += if operator == b'+' { next } else { -next };
        }
        Some(value)
    }

    fn product(&mut self, first: Option<f64>) -> Option<f64> {
        let mut value = match first {
            Some(value) => value,
            None => self.factor()?,
        };
        while let Some(operator) = self.take(b"*/") {
            let next = self.factor()?;
            value = if operator == b'*' { value * next } else { value / next };
        }
        Some(value)
    }

    fn factor(&mut self) -> Option<f64> {
        if self.take(b"-").is_some() {
            return self.factor().map(|value| -value);
        }
        if self.take(b"(").is_some() {
            let value = self.sum(None)?;
            self.take(b")")?;
            return Some(value);
        }
        self.peek()?;
        let start = self.at;
        while self.text.get(self.at).is_some_and(|next| next.is_ascii_digit() || matches!(next, b'.' | b',')) {
            self.at += 1;
        }
        let digits = std::str::from_utf8(&self.text[start..self.at]).ok()?.replace(',', ".");
        let number = digits.parse::<f64>().ok()?;
        if self.take(b"%").is_some() {
            return Some(number / 100.0 * self.current);
        }
        self.peek();
        let Some((name, factor)) = UNITS.iter().find(|(name, _)| self.text[self.at..].starts_with(name.as_bytes())) else { return Some(number) };
        let unit = self.unit?;
        self.at += name.len();
        Some(number * factor / unit)
    }
}

/// 🧮️ The value `source` asks for: `+ - * /`, parentheses, `%` of the current value and, for a length typed in `unit`,
/// explicit unit names. A leading `+`, `*` or `/` continues from the current value; a leading `-` is a negative number.
/// `current` and the answer are in CSS pixels for a length, else plain numbers.
pub fn evaluate(source: &str, current: f64, unit: Option<&str>) -> Option<f64> {
    let source = source.trim();
    if source.is_empty() || source.len() > LENGTH || !source.is_ascii() {
        return None;
    }
    let factor = match unit {
        Some(unit) => Some(unit_factor(unit)?),
        None => None,
    };
    let scale = factor.unwrap_or(1.0);
    let mut expression = Expression { text: source.as_bytes(), at: 0, current: current / scale, unit: factor };
    let value = if source.starts_with('+') {
        expression.at = 1;
        let added = expression.sum(None)?;
        expression.current + added
    } else {
        let first = source.starts_with(['*', '/']).then_some(expression.current);
        expression.sum(first)?
    };
    let value = value * scale;
    (expression.peek().is_none() && value.is_finite()).then_some(value)
}

/// 🔁️ The pixels a field commits. The round trip rule: text left as it was shown keeps the stored value exactly, so
/// rounding for display never changes a document.
pub fn commit_length(source: &str, current: f64, unit: &str, locale: &str) -> Option<f64> {
    let shown = format_length(current, unit, locale);
    if shown.as_deref() == Some(source.trim()) {
        return Some(current);
    }
    evaluate(source, current, Some(unit))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
