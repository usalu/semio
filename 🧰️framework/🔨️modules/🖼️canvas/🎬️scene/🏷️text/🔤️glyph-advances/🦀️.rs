//! 🔤️ Text width from the shared glyph advance table: the one measure the engine and every presentation use, without a font at hand.

use std::collections::HashMap;
use std::sync::OnceLock;

/// 🗂️ The table file, the data twin of its schema `semio.canvas.glyph-advances/v1`.
pub const GLYPH_ADVANCE_TABLE: &str = include_str!("🔣️.json");

/// 🏷️ Identity of the table a published label frame was measured with.
pub const GLYPH_ADVANCE_TABLE_ID: &str = "semio.canvas.glyph-advances/v1";

struct Table {
    units_per_em: f64,
    line_height: f64,
    fallback: u32,
    wide_advance: u32,
    joiner: u32,
    glyphs: HashMap<u32, u32>,
    zero_width: Vec<(u32, u32)>,
    wide: Vec<(u32, u32)>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let document: serde_json::Value = serde_json::from_str(GLYPH_ADVANCE_TABLE).expect("the glyph advance table is json");
        let number = |key: &str| document[key].as_f64().unwrap_or_else(|| panic!("glyph advance table: {key}"));
        let ranges = |key: &str| {
            document[key]
                .as_array()
                .unwrap_or_else(|| panic!("glyph advance table: {key}"))
                .iter()
                .map(|range| (range[0].as_u64().unwrap_or_default() as u32, range[1].as_u64().unwrap_or_default() as u32))
                .collect()
        };
        Table {
            units_per_em: number("unitsPerEm"),
            line_height: number("lineHeight"),
            fallback: number("fallbackAdvance") as u32,
            wide_advance: number("wideAdvance") as u32,
            joiner: number("joiner") as u32,
            glyphs: document["glyphs"]
                .as_object()
                .expect("glyph advance table: glyphs")
                .iter()
                .filter_map(|(code, advance)| Some((code.parse().ok()?, advance.as_u64()? as u32)))
                .collect(),
            zero_width: ranges("zeroWidth"),
            wide: ranges("wide"),
        }
    })
}

/// ↔️ Width of one line of `text` at `px`.
pub fn label_table_width(text: &str, px: f64) -> f64 {
    let table = table();
    let within = |ranges: &[(u32, u32)], code: u32| ranges.iter().any(|(first, last)| code >= *first && code <= *last);
    let mut units = 0u64;
    let mut joined = false;
    for character in text.chars() {
        let code = u32::from(character);
        if code == table.joiner {
            joined = true;
            continue;
        }
        if within(&table.zero_width, code) {
            continue;
        }
        if std::mem::take(&mut joined) {
            continue;
        }
        units += u64::from(table.glyphs.get(&code).copied().unwrap_or_else(|| if within(&table.wide, code) { table.wide_advance } else { table.fallback }));
    }
    units as f64 * px / table.units_per_em
}

/// 📏️ Line box height per px of text size.
pub fn label_table_line_height() -> f64 {
    table().line_height
}
