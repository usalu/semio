//! 📏️ Page formats and orientation. Both are read from a page's width and height and never stored; a document measures in
//! points (72 to the inch), so ISO 216 millimetres and ANSI inches are converted and rounded to whole points.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::faults::{PAGE_FORMAT_UNKNOWN, PAGE_UNKNOWN};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Page;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_content::change_page_height::ChangePageHeight;
use semio_s_artifact_layout_layout_mutations_content::change_page_width::ChangePageWidth;

/// 📐️ Points per inch.
pub const POINTS_PER_INCH: f64 = 72.0;
/// 📐️ Millimetres per inch.
pub const MILLIMETRES_PER_INCH: f64 = 25.4;
/// 🎯️ How far a side may lie from a format's and still be that format: a rounded or exact conversion both match.
pub const FORMAT_TOLERANCE: f64 = 1.0;

/// 📄️ The id of equal sides.
pub const SQUARE: &str = "square";
/// 📄️ The id of every size no format names.
pub const CUSTOM: &str = "custom";
/// ↕️ The orientation ids.
pub const PORTRAIT: &str = "portrait";
pub const LANDSCAPE: &str = "landscape";

/// 📄️ One named paper or screen size `[short, long]` in the unit that defines it.
pub struct PageFormat {
    pub id: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub sides: [f64; 2],
    pub per_inch: f64,
    /// 🖥️ A screen format is set landscape; paper keeps the page's orientation.
    pub screen: bool,
}

const fn iso(id: &'static str, name: &'static str, short: f64, long: f64) -> PageFormat {
    PageFormat { id, en: name, de: name, sides: [short, long], per_inch: MILLIMETRES_PER_INCH, screen: false }
}

const fn ansi(id: &'static str, en: &'static str, de: &'static str, short: f64, long: f64) -> PageFormat {
    PageFormat { id, en, de, sides: [short, long], per_inch: 1.0, screen: false }
}

/// 🗂️ The named formats, ISO 216 in millimetres, ANSI and the 16:9 slide (13⅓ × 7½ in) in inches.
pub const PAGE_FORMATS: [PageFormat; 7] = [
    iso("a3", "A3", 297.0, 420.0),
    iso("a4", "A4", 210.0, 297.0),
    iso("a5", "A5", 148.0, 210.0),
    ansi("letter", "Letter", "Letter", 8.5, 11.0),
    ansi("legal", "Legal", "Legal", 8.5, 14.0),
    ansi("tabloid", "Tabloid", "Tabloid", 11.0, 17.0),
    PageFormat { id: "slide-16-9", en: "16:9 Slide", de: "16:9-Folie", sides: [7.5, 40.0 / 3.0], per_inch: 1.0, screen: true },
];

/// 🗣️ Every format choice `(id, en, de)`: the named formats, then square and custom.
pub fn choices() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> + Clone {
    PAGE_FORMATS.iter().map(|format| (format.id, format.en, format.de)).chain([(SQUARE, "Square", "Quadrat"), (CUSTOM, "Custom", "Benutzerdefiniert")])
}

/// 🗣️ The orientation choices `(id, en, de)`.
pub const ORIENTATIONS: [(&str, &str, &str); 2] = [(PORTRAIT, "Portrait", "Hochformat"), (LANDSCAPE, "Landscape", "Querformat")];

impl PageFormat {
    /// 📐️ `[short, long]` in whole points.
    pub fn points(&self) -> [f64; 2] {
        self.sides.map(|side| (side * POINTS_PER_INCH / self.per_inch).round())
    }
}

/// 🔎️ The format id `width` × `height` is, in either orientation.
pub fn format_of(width: f64, height: f64) -> &'static str {
    if (width - height).abs() <= f64::EPSILON * width.abs().max(1.0) {
        return SQUARE;
    }
    let (short, long) = (width.min(height), width.max(height));
    PAGE_FORMATS.iter().find(|format| { let [a, b] = format.points(); (short - a).abs() <= FORMAT_TOLERANCE && (long - b).abs() <= FORMAT_TOLERANCE }).map_or(CUSTOM, |format| format.id)
}

/// ↕️ Landscape when wider than high; a square counts as portrait.
pub fn orientation_of(width: f64, height: f64) -> &'static str {
    if width > height { LANDSCAPE } else { PORTRAIT }
}

/// 📐️ The size `format` gives a page of `width` × `height`; `None` for an unknown id.
pub fn formatted(format: &str, width: f64, height: f64) -> Option<[f64; 2]> {
    match format {
        CUSTOM => Some([width, height]),
        SQUARE => Some([width.min(height); 2]),
        id => PAGE_FORMATS.iter().find(|row| row.id == id).map(|row| {
            let [short, long] = row.points();
            if row.screen || width > height { [long, short] } else { [short, long] }
        }),
    }
}

/// 🔃️ The sides of `width` × `height` in `orientation`; `None` for an unknown one.
pub fn oriented(orientation: &str, width: f64, height: f64) -> Option<[f64; 2]> {
    let (short, long) = (width.min(height), width.max(height));
    match orientation {
        PORTRAIT => Some([short, long]),
        LANDSCAPE => Some([long, short]),
        _ => None,
    }
}

/// 🧬️ The mutations of a `format` or `orientation` write: only the sides that change, applied as one step.
pub fn mutations(page: &Page, field: &str, value: &str) -> Result<Vec<LayoutMutation>, Fault> {
    let size = match field {
        "format" => formatted(value.trim(), page.width, page.height),
        _ => oriented(value.trim(), page.width, page.height),
    };
    let [width, height] = size.ok_or_else(|| PAGE_FORMAT_UNKNOWN.fault())?;
    let mut mutations = Vec::new();
    if width != page.width {
        mutations.push(LayoutMutation::ChangePageWidth(ChangePageWidth { id: page.id.clone(), new_width: width }));
    }
    if height != page.height {
        mutations.push(LayoutMutation::ChangePageHeight(ChangePageHeight { id: page.id.clone(), new_height: height }));
    }
    Ok(mutations)
}

/// 📄️ `setPageFormat` — sizes the named page, else the shown one, to a format.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-page-format")]
pub struct SetPageFormat {
    pub format: String,
    #[value(default)]
    pub page_id: Option<String>,
}

/// 🔃️ `setPageOrientation` — turns the named page, else the shown one, upright or across.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-page-orientation")]
pub struct SetPageOrientation {
    pub orientation: String,
    #[value(default)]
    pub page_id: Option<String>,
}

fn write(doc: &ArtifactView<'_, LayoutSnapshot>, page_id: Option<&str>, field: &str, value: &str) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let document = doc.snapshot;
    let page = match page_id.filter(|id| !id.is_empty()) {
        Some(id) => document.pages.iter().find(|page| page.id == id),
        None => document.pages.first(),
    };
    Ok(Emit::mutations(mutations(page.ok_or_else(|| PAGE_UNKNOWN.fault())?, field, value)?))
}

pub fn set_format(payload: &SetPageFormat, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    write(doc, payload.page_id.as_deref(), "format", &payload.format)
}

pub fn set_orientation(payload: &SetPageOrientation, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    write(doc, payload.page_id.as_deref(), "orientation", &payload.orientation)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
