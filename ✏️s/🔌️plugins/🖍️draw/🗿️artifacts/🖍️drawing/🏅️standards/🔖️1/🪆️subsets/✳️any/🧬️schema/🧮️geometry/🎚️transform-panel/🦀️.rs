//! 🎚️ The numbers of the transform panel: unit arithmetic, the nine reference points, the world matrix one edited field
//! asks for and the ephemeral panel options carried as option ids.

/// 📏️ The length units the panel types in; a drawing coordinate is one CSS pixel.
pub const UNITS: [(&str, f64); 3] = [("px", 1.0), ("mm", 96.0 / 25.4), ("pt", 96.0 / 72.0)];
/// 🪜️ The small and large keyboard nudge steps a user may choose between, in drawing units.
pub const SMALL_STEPS: [f64; 5] = [0.1, 0.5, 1.0, 2.0, 5.0];
/// 🪜️ See [`SMALL_STEPS`].
pub const LARGE_STEPS: [f64; 5] = [5.0, 10.0, 20.0, 50.0, 100.0];
const LENGTH: usize = 64;

/// ⚙️ Where the panel measures from, how it couples width and height, what it types in and how far a nudge moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelOptions {
    pub reference: u8,
    pub lock: bool,
    pub unit: &'static str,
    pub small: f64,
    pub large: f64,
}

impl Default for PanelOptions {
    fn default() -> Self { Self { reference: 0, lock: false, unit: "px", small: 1.0, large: 10.0 } }
}

/// 📖️ The options named by `ids`; an unknown id is ignored.
pub fn panel_options<'a>(ids: impl IntoIterator<Item = &'a str>) -> PanelOptions {
    let mut options = PanelOptions::default();
    for id in ids {
        let (name, value) = id.split_once(':').unwrap_or((id, ""));
        match name {
            "reference" => if let Some(point) = value.parse::<u8>().ok().filter(|point| *point < 9) { options.reference = point; },
            "lock" => options.lock = value == "true",
            "unit" => if let Some((unit, _)) = UNITS.iter().find(|(unit, _)| *unit == value) { options.unit = unit; },
            "small" => if let Some(step) = SMALL_STEPS.into_iter().find(|step| step.to_string() == value) { options.small = step; },
            "large" => if let Some(step) = LARGE_STEPS.into_iter().find(|step| step.to_string() == value) { options.large = step; },
            _ => {}
        }
    }
    options
}

/// 🆔️ The ids that hold `options`, one per setting.
pub fn option_ids(options: &PanelOptions) -> [String; 5] {
    [format!("reference:{}", options.reference), format!("lock:{}", options.lock), format!("unit:{}", options.unit), format!("small:{}", options.small), format!("large:{}", options.large)]
}

/// 📏️ Drawing units per typed `unit`.
pub fn unit_factor(unit: &str) -> Option<f64> { UNITS.iter().find(|(name, _)| *name == unit).map(|(_, factor)| *factor) }

struct Expression<'a> {
    text: &'a [u8],
    at: usize,
    current: f64,
    unit: Option<f64>,
}

impl Expression<'_> {
    fn peek(&mut self) -> Option<u8> {
        while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) { self.at += 1; }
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
        let mut value = match first { Some(value) => value, None => self.factor()? };
        while let Some(operator) = self.take(b"*/") {
            let next = self.factor()?;
            value = if operator == b'*' { value * next } else { value / next };
        }
        Some(value)
    }

    fn factor(&mut self) -> Option<f64> {
        if self.take(b"-").is_some() { return self.factor().map(|value| -value); }
        if self.take(b"(").is_some() {
            let value = self.sum(None)?;
            self.take(b")")?;
            return Some(value);
        }
        self.peek()?;
        let start = self.at;
        while self.text.get(self.at).is_some_and(|next| next.is_ascii_digit() || matches!(next, b'.' | b',')) { self.at += 1; }
        let digits = std::str::from_utf8(&self.text[start..self.at]).ok()?.replace(',', ".");
        let number = digits.parse::<f64>().ok()?;
        if self.take(b"%").is_some() { return Some(number / 100.0 * self.current); }
        self.peek();
        let Some((name, factor)) = UNITS.iter().find(|(name, _)| self.text[self.at..].starts_with(name.as_bytes())) else { return Some(number) };
        let unit = self.unit?;
        self.at += name.len();
        Some(number * factor / unit)
    }
}

/// 🧮️ The value `source` asks for, in the unit of `current`: `+ - * /`, parentheses, `%` of the current value and, for a
/// length typed in `unit`, explicit `px`, `mm` or `pt`. A leading `+`, `*` or `/` continues from the current value; a
/// leading `-` is a negative number. `current` and the answer are in drawing units.
pub fn evaluate(source: &str, current: f64, unit: Option<&str>) -> Option<f64> {
    let source = source.trim();
    if source.is_empty() || source.len() > LENGTH || !source.is_ascii() { return None; }
    let factor = match unit { Some(unit) => Some(unit_factor(unit)?), None => None };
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

/// 📍️ One of the nine points of `[x, y, width, height]`, row by row from the top left.
pub fn reference_point([x, y, width, height]: [f64; 4], reference: u8) -> [f64; 2] {
    [x + width * f64::from(reference % 3) / 2.0, y + height * f64::from(reference / 3) / 2.0]
}

/// ↗️ The world matrix that makes `field` of the selection read `value`, keeping the reference point of `bounds`:
/// `x` and `y` move it, `width` and `height` scale about it (negative mirrors, `lock` keeps the proportion), `rotation`
/// and `skew` turn by `value` degrees about it.
pub fn panel_matrix(field: &str, bounds: [f64; 4], reference: u8, lock: bool, value: f64) -> Option<[f64; 6]> {
    let [x, y] = reference_point(bounds, reference);
    let matrix = match field {
        "x" => [1.0, 0.0, 0.0, 1.0, value - x, 0.0],
        "y" => [1.0, 0.0, 0.0, 1.0, 0.0, value - y],
        "width" | "height" => {
            let extent = bounds[if field == "width" { 2 } else { 3 }];
            if extent <= 0.0 || value == 0.0 { return None; }
            let factor = value / extent;
            let other = if lock { factor.abs() } else { 1.0 };
            let [across, down] = if field == "width" { [factor, other] } else { [other, factor] };
            [across, 0.0, 0.0, down, x * (1.0 - across), y * (1.0 - down)]
        }
        "rotation" => {
            let (sin, cos) = value.to_radians().sin_cos();
            [cos, sin, -sin, cos, x - cos * x + sin * y, y - sin * x - cos * y]
        }
        "skew" => {
            if value.abs() >= 89.9 { return None; }
            let slope = value.to_radians().tan();
            [1.0, 0.0, slope, 1.0, -slope * y, 0.0]
        }
        _ => return None,
    };
    matrix.iter().all(|entry| entry.is_finite()).then_some(matrix)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
