//! 📐️ Authored paragraph typography of a text layer; every absent member keeps the plain single-style run.

/// 📏️ Line advance in font sizes of a text without authored line height.
pub const DEFAULT_TEXT_LINE_HEIGHT: f64 = 1.2;
/// 📏️ Largest authored line height in font sizes.
pub const MAX_TEXT_LINE_HEIGHT: f64 = 16.0;
/// ↔️ Largest authored magnitude of letter spacing and box width in layer units.
pub const MAX_TEXT_EXTENT: f64 = 1e6;

/// ⚖️ Weight of a text without authored weight.
pub const DEFAULT_TEXT_WEIGHT: u16 = 400;
/// ⚖️ Weight of bold text.
pub const BOLD_TEXT_WEIGHT: u16 = 700;

/// ↔️ Horizontal placement of every line against the text origin or inside the text box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub enum TextAlignment { #[default] Start, Center, End }

impl TextAlignment {
    pub const fn as_str(self) -> &'static str {
        match self { Self::Start => "start", Self::Center => "center", Self::End => "end" }
    }
    pub fn parse(value: &str) -> Result<Self, &'static str> {
        match value { "start" => Ok(Self::Start), "center" => Ok(Self::Center), "end" => Ok(Self::End), _ => Err("drawing.text.invalid-text-alignment") }
    }
    /// ↔️ Share of the free width that precedes a line.
    pub const fn factor(self) -> f64 {
        match self { Self::Start => 0.0, Self::Center => 0.5, Self::End => 1.0 }
    }
}

/// 📐️ Paragraph facet of a text layer: alignment, wrapping box width, line height and letter spacing.
#[derive(Clone, Copy, Debug, Default, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingTextTypography {
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub align: Option<TextAlignment>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub box_width: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub line_height: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub letter_spacing: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub italic: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub weight: Option<u16>,
}

impl DrawingTextTypography {
    pub fn alignment(&self) -> TextAlignment {
        self.align.unwrap_or_default()
    }
    pub fn line_height_or_default(&self) -> f64 {
        self.line_height.unwrap_or(DEFAULT_TEXT_LINE_HEIGHT)
    }
    pub fn letter_spacing_or_default(&self) -> f64 {
        self.letter_spacing.unwrap_or(0.0)
    }
    pub fn italic_or_default(&self) -> bool {
        self.italic.unwrap_or(false)
    }
    pub fn weight_or_default(&self) -> u16 {
        self.weight.unwrap_or(DEFAULT_TEXT_WEIGHT)
    }
    /// ✅️ Whether every authored member lies in its admitted range.
    pub fn valid(&self) -> bool {
        self.box_width.is_none_or(|width| width > 0.0 && width <= MAX_TEXT_EXTENT)
            && self.line_height.is_none_or(|height| height > 0.0 && height <= MAX_TEXT_LINE_HEIGHT)
            && self.letter_spacing.is_none_or(|spacing| spacing.abs() <= MAX_TEXT_EXTENT)
            && self.weight.is_none_or(|weight| (1..=1000).contains(&weight))
    }
    /// 🧽️ The stored form: defaults are absent and an all-default facet is no facet.
    pub fn canonical(self) -> Option<Self> {
        let value = Self {
            align: self.align.filter(|align| *align != TextAlignment::Start),
            box_width: self.box_width.filter(|width| *width != 0.0),
            line_height: self.line_height.filter(|height| *height != DEFAULT_TEXT_LINE_HEIGHT),
            letter_spacing: self.letter_spacing.filter(|spacing| *spacing != 0.0),
            italic: self.italic.filter(|italic| *italic),
            weight: self.weight.filter(|weight| *weight != DEFAULT_TEXT_WEIGHT),
        };
        (value != Self::default()).then_some(value)
    }
}

/// 📏️ Font-independent `[x, y, width, height]` of a text block relative to its origin: every scalar advances 0.6 font sizes plus the letter spacing, and a box wraps at whole words.
pub fn text_fallback_rectangle(content: &(impl semio_framework_value::paged::Utf8Text + ?Sized), size: f64, typography: Option<&DrawingTextTypography>) -> [f64; 4] {
    let typography = typography.copied().unwrap_or_default();
    let advance = size * 0.6 + typography.letter_spacing_or_default();
    let limit = typography.box_width.filter(|_| advance > 0.0).map(|width| ((width / advance) as usize).max(1));
    let (mut lines, mut widest, mut used, mut word, mut spaces) = (1usize, 0usize, 0usize, 0usize, 0usize);
    let mut carriage = false;
    for index in 0..content.text_chunk_count() {
        for scalar in content.text_chunk(index).unwrap_or("").chars() {
            if scalar == '\n' && carriage {
                carriage = false;
                continue;
            }
            carriage = scalar == '\r';
            match scalar {
                '\n' | '\r' => {
                    widest = widest.max(used);
                    (lines, used, word, spaces) = (lines + 1, 0, 0, 0);
                }
                ' ' | '\t' => (spaces, word) = (spaces + 1, 0),
                _ => {
                    word += 1;
                    used += spaces + 1;
                    spaces = 0;
                    if let Some(limit) = limit.filter(|limit| used > *limit) {
                        let carried = if word < used { word.min(limit) } else { 1 };
                        widest = widest.max((used - carried).min(limit));
                        (lines, used) = (lines + 1, carried);
                    }
                }
            }
        }
    }
    widest = widest.max(used);
    let width = typography.box_width.unwrap_or_else(|| (widest as f64 * advance).max(0.0));
    let x = if typography.box_width.is_some() { 0.0 } else { -width * typography.alignment().factor() };
    [x, 0.0, width, lines as f64 * size * typography.line_height_or_default()]
}

#[cfg(test)]
mod tests {
    #[test]
    fn extents_and_stored_form_follow_the_shared_law() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for row in law["extents"].as_array().unwrap() {
            let typography: super::DrawingTextTypography = serde_json::from_value(row["typography"].clone()).unwrap();
            let rectangle = super::text_fallback_rectangle(row["content"].as_str().unwrap(), row["size"].as_f64().unwrap(), Some(&typography));
            let expected: [f64; 4] = serde_json::from_value(row["rectangle"].clone()).unwrap();
            assert!(rectangle.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9), "{}: {rectangle:?}", row["name"]);
        }
        for row in law["canonical"].as_array().unwrap() {
            let typography: super::DrawingTextTypography = serde_json::from_value(row["typography"].clone()).unwrap();
            let stored: Option<super::DrawingTextTypography> = serde_json::from_value(row["stored"].clone()).unwrap();
            assert_eq!(typography.canonical(), stored);
        }
    }
}
