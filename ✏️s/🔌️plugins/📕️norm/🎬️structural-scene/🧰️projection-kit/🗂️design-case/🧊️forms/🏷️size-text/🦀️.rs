//! 🏷️ Size texts: the sentence that states the entered size of a drawn thing and says so when a dimension is only assumed or the picture is drawn at another size, in English and German; one rule for every norm.

use norm::german_number;

const TOLERANCE: f64 = 1e-9;
const DIGITS_MAX: usize = 9;
const KILOMETRE: f64 = 1e3;
const SCIENTIFIC: f64 = 1e6;
const ENTERED_DIGITS: f64 = 8.0;

/// 📏️ How a size is written: metres with at least two decimals or millimetres, an entered value with every digit entered and a computed one with at least three significant digits; from one kilometre on always in metres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeUnit {
    Metre,
    Millimetre,
}

impl SizeUnit {
    fn scaled(self, metres: f64) -> f64 {
        if self == Self::Metre { metres } else { metres * 1e3 }
    }

    /// ✍️ `metres` as entered: as many decimals as read the same value again; a value of more than eight digits is a computed one.
    fn number(self, metres: f64) -> String {
        let value = self.scaled(metres);
        if value.abs() >= SCIENTIFIC { return format!("{value:.2e}"); }
        let magnitude = value.abs().log10().floor();
        let magnitude = if magnitude.is_finite() { magnitude } else { 0.0 };
        let exact = (self.digits()..=(ENTERED_DIGITS - 1.0 - magnitude).max(0.0) as usize).find(|n| format!("{value:.n$}").parse::<f64>().is_ok_and(|read| (read - value).abs() <= value.abs() * TOLERANCE));
        let digits = exact.unwrap_or_else(|| ((2.0 - magnitude).max(0.0) as usize).clamp(self.digits(), DIGITS_MAX));
        format!("{value:.digits$}")
    }

    /// 🧮️ A computed `metres` that stands beside the text `entered`: more decimals while the two read alike.
    fn beside(self, metres: f64, entered: &str) -> String {
        let value = self.scaled(metres);
        let shown = self.number(metres);
        if shown != entered { return shown; }
        (self.digits()..DIGITS_MAX).map(|n| format!("{value:.n$}")).find(|text| text != entered).unwrap_or_else(|| format!("{value:.DIGITS_MAX$}"))
    }

    fn size(self, [a, b, c]: [String; 3]) -> String {
        if self == Self::Metre { format!("{a} x {b} x {c} m") } else { format!("{a} × {b} × {c} mm") }
    }

    const fn digits(self) -> usize {
        if matches!(self, Self::Metre) { 2 } else { 0 }
    }
}

/// 🔤️ The name of one dimension of a size text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimensionName {
    Length,
    Width,
    Height,
    Thickness,
    Diameter,
}

impl DimensionName {
    pub const BOX: [Self; 3] = [Self::Length, Self::Width, Self::Height];

    const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::Length => ("length", "Länge"),
            Self::Width => ("width", "Breite"),
            Self::Height => ("height", "Höhe"),
            Self::Thickness => ("thickness", "Dicke"),
            Self::Diameter => ("diameter", "Durchmesser"),
        }
    }
}

/// 📏️ A stated dimension in metres as it was entered, zero and negative included; the drawn one when none is stated.
pub fn stated(entered: Option<f64>, drawn: f64) -> f64 {
    entered.filter(|m| m.is_finite()).unwrap_or(drawn)
}

/// 🏷️ The entered size in metres `(en, de)`, followed in brackets by the names of the dimensions that nobody entered (their number is only the one of the picture) and by the drawn size when the picture differs: shortened when every differing dimension is drawn smaller, else named as the one the drawing shows. German numbers have the decimal comma.
pub fn size_text(entered: [f64; 3], drawn: [f64; 3], assumed: &[DimensionName], unit: SizeUnit) -> (String, String) {
    let unit = if entered.iter().chain(&drawn).any(|m| m.abs() >= KILOMETRE) { SizeUnit::Metre } else { unit };
    let differs = |i: usize| (entered[i] - drawn[i]).abs() > TOLERANCE;
    let stated = entered.map(|m| unit.number(m));
    let shown = unit.size(std::array::from_fn(|i| if differs(i) { unit.beside(drawn[i], &stated[i]) } else { stated[i].clone() }));
    let size = unit.size(stated);
    let (size_de, shown_de) = (german_number(&size), german_number(&shown));
    let names = |word: fn((&'static str, &'static str)) -> &'static str| assumed.iter().map(|name| word(name.text())).collect::<Vec<_>>().join(", ");
    let mut notes = Vec::new();
    if !assumed.is_empty() {
        notes.push((format!("assumed, not entered: {}", names(|t| t.0)), format!("angenommen, nicht eingegeben: {}", names(|t| t.1))));
    }
    if (0..3).any(differs) {
        notes.push(if (0..3).filter(|i| differs(*i)).all(|i| drawn[i] < entered[i]) { (format!("the drawing is shortened to {shown}"), format!("die Zeichnung ist verkürzt auf {shown_de}")) } else { (format!("the drawing shows {shown} instead"), format!("die Zeichnung zeigt stattdessen {shown_de}")) });
    }
    if notes.is_empty() {
        return (size, size_de);
    }
    let (en, de): (Vec<String>, Vec<String>) = notes.into_iter().unzip();
    (format!("{size} ({})", en.join("; ")), format!("{size_de} ({})", de.join("; ")))
}
