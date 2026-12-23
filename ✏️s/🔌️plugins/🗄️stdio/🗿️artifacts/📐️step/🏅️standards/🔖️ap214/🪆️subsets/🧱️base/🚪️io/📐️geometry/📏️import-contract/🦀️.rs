//! 📏️ Import contract: the declared length units of a STEP document, what a reader adjusted and the typed refusals of its readers. See [`super`].

/// 🚫️ The retained reader's fixed solid capacity is exceeded.
pub const TOO_MANY_SOLIDS: &str = "step.import.too-many-solids: the retained reader certifies at most 64 solids per document / der schrittweise Leser prüft höchstens 64 Körper je Dokument";
/// 🚫️ A declared length unit has no readable factor and the reader has no way to report an assumed one.
pub const UNSUPPORTED_LENGTH_UNIT: &str = "step.import.length-unit: a length unit of the document has no readable factor and this import cannot report an assumed one / eine Längeneinheit des Dokuments hat keinen lesbaren Faktor, und dieser Import kann keinen angenommenen melden";
/// 🚫️ The document declares two different length units and the reader cannot assign them to solids.
pub const MIXED_LENGTH_UNITS: &str = "step.import.mixed-length-units: the document declares different length units / das Dokument vereinbart verschiedene Längeneinheiten";

/// 🔧️ What a STEP reader adjusted so that the document still has a result.
#[derive(Clone, Debug, PartialEq)]
pub enum StepAdjustment {
    LengthUnitConverted { unit: String, millimetres: f64 },
    LengthUnitAssumed,
    SolidsCombined { count: usize },
    PlacementsNotApplied { count: usize },
}

impl StepAdjustment {
    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::LengthUnitConverted { .. } => Self::LENGTH_UNIT_CONVERTED,
            Self::LengthUnitAssumed => "step.import.length-unit-assumed",
            Self::SolidsCombined { .. } => Self::SOLIDS_COMBINED,
            Self::PlacementsNotApplied { .. } => "step.import.placements-not-applied",
        }
    }

    /// 🔖️ Code of a converted length unit.
    pub const LENGTH_UNIT_CONVERTED: &'static str = "step.import.length-unit-converted";
    /// 🔖️ Code of several combined solids.
    pub const SOLIDS_COMBINED: &'static str = "step.import.solids-combined";

    /// ✍️ Writes the converted-unit sentence without allocating.
    pub fn write_converted(unit: &str, millimetres: f64, german: bool, out: &mut dyn std::fmt::Write) -> std::fmt::Result {
        if german { write!(out, "Längen aus der Einheit {unit} umgerechnet (1 {unit} = {millimetres} mm)") } else { write!(out, "Lengths converted from the unit {unit} (1 {unit} = {millimetres} mm)") }
    }

    /// ✍️ Writes the combined-solids sentence without allocating.
    pub fn write_combined(count: usize, german: bool, out: &mut dyn std::fmt::Write) -> std::fmt::Result {
        if german { write!(out, "Die Datei enthält mehrere Körper: alle {count} wurden zu einem Verbund zusammengefasst") } else { write!(out, "The file holds several solids: all {count} were combined into one compound") }
    }

    fn texts(write: impl Fn(bool, &mut dyn std::fmt::Write) -> std::fmt::Result) -> (String, String) {
        let mut texts = (String::new(), String::new());
        let _ = write(false, &mut texts.0);
        let _ = write(true, &mut texts.1);
        texts
    }

    /// 🌍️ What was adjusted, in English and German.
    pub fn text(&self) -> (String, String) {
        match self {
            Self::LengthUnitConverted { unit, millimetres } => Self::texts(|german, out| Self::write_converted(unit, *millimetres, german, out)),
            Self::LengthUnitAssumed => ("A length unit of the file has no readable factor: its numbers were read as millimetres".into(), "Eine Längeneinheit der Datei hat keinen lesbaren Faktor: ihre Zahlen wurden als Millimeter gelesen".into()),
            Self::SolidsCombined { count } => Self::texts(|german, out| Self::write_combined(*count, german, out)),
            Self::PlacementsNotApplied { count } => (format!("Instance placements are not applied: {count} left out, their solids stay where they are defined"), format!("Instanzplatzierungen werden nicht angewendet: {count} ausgelassen, ihre Körper bleiben dort, wo sie definiert sind")),
        }
    }
}

impl std::fmt::Display for StepAdjustment {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (english, german) = self.text();
        write!(formatter, "{}: {english} / {german}", self.code())
    }
}

/// 🔎️ Whether a complex instance is a length unit.
pub(super) fn is_length_unit(instance: &str) -> bool {
    instance.contains("LENGTH_UNIT")
}

/// 🔗️ The first instance reference in `text`.
pub(super) fn first_reference(text: &str) -> Option<u64> {
    let digits = text.split_once('#')?.1;
    digits[..digits.find(|next: char| !next.is_ascii_digit()).unwrap_or(digits.len())].parse().ok()
}

fn conversion(instance: &str) -> Option<(&str, u64)> {
    let arguments = instance.split_once("CONVERSION_BASED_UNIT")?.1.trim_start().strip_prefix('(')?.trim_start().strip_prefix('\'')?;
    let (name, rest) = arguments.split_once('\'')?;
    Some((name, first_reference(rest)?))
}

fn measured(measure: &str) -> Option<(f64, u64)> {
    let (value, rest) = measure.split_once("LENGTH_MEASURE(")?.1.split_once(')')?;
    Some((value.trim().parse().ok()?, first_reference(rest)?))
}

/// ⚓️ The unit a conversion-based unit is defined in, which declares nothing by itself.
pub(super) fn conversion_base<'a>(instance: &str, lookup: &dyn Fn(u64) -> Option<&'a str>) -> Option<u64> {
    measured(lookup(conversion(instance)?.1)?).map(|(_, base)| base)
}

/// 📏️ Name and millimetres of the length unit a complex instance declares, `None` when no factor can be read.
///
/// 🔗️ [ISO 10303-41 `si_unit`, `conversion_based_unit`](https://www.iso.org/standard/78579.html)
pub(super) fn length_unit<'a>(instance: &str, lookup: &dyn Fn(u64) -> Option<&'a str>, depth: u8) -> Option<(String, f64)> {
    if instance.contains("CONVERSION_BASED_UNIT") {
        let (name, measure) = conversion(instance)?;
        let (value, base) = measured(lookup(measure)?)?;
        let factor = value * length_unit(lookup(base)?, lookup, depth.checked_sub(1)?)?.1;
        return (factor.is_finite() && factor > 0.0).then(|| (name.to_string(), factor));
    }
    let (prefix, name) = instance.split_once("SI_UNIT")?.1.trim_start().strip_prefix('(')?.split_once(')')?.0.split_once(',')?;
    if name.trim() != ".METRE." {
        return None;
    }
    let prefix = prefix.trim();
    let millimetres = match prefix {
        "$" => 1e3,
        ".EXA." => 1e21,
        ".PETA." => 1e18,
        ".TERA." => 1e15,
        ".GIGA." => 1e12,
        ".MEGA." => 1e9,
        ".KILO." => 1e6,
        ".HECTO." => 1e5,
        ".DECA." => 1e4,
        ".DECI." => 1e2,
        ".CENTI." => 1e1,
        ".MILLI." => 1.0,
        ".MICRO." => 1e-3,
        ".NANO." => 1e-6,
        ".PICO." => 1e-9,
        ".FEMTO." => 1e-12,
        ".ATTO." => 1e-15,
        _ => return None,
    };
    Some((format!("{}metre", prefix.trim_matches(['.', '$']).to_ascii_lowercase()), millimetres))
}

impl StepAdjustment {
    /// 📣️ This adjustment as a result notice.
    pub fn notice(&self) -> semio_framework_diagnostic::notice::Notice {
        let (english, german) = self.text();
        let params: Vec<(&str, String)> = match self {
            Self::LengthUnitConverted { unit, millimetres } => vec![("unit", unit.clone()), ("millimetres", millimetres.to_string())],
            Self::SolidsCombined { count } | Self::PlacementsNotApplied { count } => vec![("count", count.to_string())],
            Self::LengthUnitAssumed => Vec::new(),
        };
        semio_framework_diagnostic::notice::Notice::new(self.code(), &params, english, german)
    }
}
