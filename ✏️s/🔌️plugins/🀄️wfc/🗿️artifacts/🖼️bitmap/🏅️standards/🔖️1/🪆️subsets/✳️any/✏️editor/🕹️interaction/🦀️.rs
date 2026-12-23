//! 🕹️ The one selection domain of the bitmap editor: output pixels, sample pixels and palette colours, addressed by the same ids in every window, the tree and the inspector.

use crate::schema::snapshot::{BitmapPixel, BitmapSnapshot};
use crate::protocol::{DomainSelection, DomainTopology, InteractionTopology};
use semio_plugin::{GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, InteractionWrite, MergeMode, SelectionMethod, SelectionMode, SelectionSpec, TopologyNode};
use semio_ui_locale::LocalizedLabel;

pub const DOMAIN: &str = "cell";
pub const GRANULARITY_PIXEL: &str = "pixel";
pub const GRANULARITY_SAMPLE: &str = "sample";
pub const GRANULARITY_COLOR: &str = "color";

pub fn pixel_id(x: u32, y: u32) -> String {
    format!("{x}:{y}")
}

pub fn sample_id(x: u32, y: u32) -> String {
    format!("s:{x}:{y}")
}

pub fn color_id(index: u32) -> String {
    format!("color:{index}")
}

fn pair(text: &str) -> Option<(u32, u32)> {
    let (x, y) = text.split_once(':')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

pub fn parse_pixel(id: &str) -> Option<BitmapPixel> {
    pair(id).map(|(x, y)| BitmapPixel { x, y })
}

pub fn parse_sample(id: &str) -> Option<(u32, u32)> {
    pair(id.strip_prefix("s:")?)
}

pub fn parse_color(id: &str) -> Option<u32> {
    id.strip_prefix("color:")?.parse().ok()
}

/// 🧭️ `cells` as ascending row-major output pixels inside the extent, each once.
pub fn output_cells(snapshot: &BitmapSnapshot, ids: impl IntoIterator<Item = BitmapPixel>) -> Vec<BitmapPixel> {
    let (width, height) = (snapshot.output.width, snapshot.output.height);
    let rows: std::collections::BTreeSet<(u32, u32)> = ids.into_iter().filter(|cell| cell.x < width && cell.y < height).map(|cell| (cell.y, cell.x)).collect();
    rows.into_iter().map(|(y, x)| BitmapPixel { x, y }).collect()
}

/// 🎯️ The output pixels a command addresses: the named `ids`, else the selected ones.
pub fn addressed_cells(snapshot: &BitmapSnapshot, ids: &[String], selection: Option<&DomainSelection>) -> Vec<BitmapPixel> {
    let ids = match (ids.is_empty(), selection) {
        (true, Some(selection)) => selection.ids.as_slice(),
        _ => ids,
    };
    output_cells(snapshot, ids.iter().filter_map(|id| parse_pixel(id)))
}

pub fn selected_pixels(snapshot: &BitmapSnapshot, selection: Option<&DomainSelection>) -> Vec<BitmapPixel> {
    addressed_cells(snapshot, &[], selection)
}

pub fn selected_samples(selection: Option<&DomainSelection>) -> Vec<(u32, u32)> {
    selection.map(|selection| selection.ids.iter().filter_map(|id| parse_sample(id)).collect()).unwrap_or_default()
}

pub fn selected_colors(selection: Option<&DomainSelection>) -> Vec<u32> {
    selection.map(|selection| selection.ids.iter().filter_map(|id| parse_color(id)).collect()).unwrap_or_default()
}

/// ▭️ Every cell of the rectangle two corner cells span inside a `width` × `height` grid, row-major.
pub fn rectangle(first: (i64, i64), second: (i64, i64), width: u32, height: u32) -> Vec<(u32, u32)> {
    let span = |a: i64, b: i64, extent: u32| (a.min(b).max(0), a.max(b).min(i64::from(extent) - 1));
    let (left, right) = span(first.0, second.0, width);
    let (top, bottom) = span(first.1, second.1, height);
    (top..=bottom).flat_map(|y| (left..=right).map(move |x| (x as u32, y as u32))).collect()
}

/// 🎚️ How the modifier keys of a pointer release combine with the current selection.
pub fn merge_of(shift: bool, toggle: bool) -> MergeMode {
    match (shift, toggle) {
        (true, true) => MergeMode::Invertive,
        (true, false) => MergeMode::Additive,
        (false, true) => MergeMode::Subtractive,
        (false, false) => MergeMode::Replace,
    }
}

/// 🕹️ A write of `ids` of one granularity into the domain.
pub fn write(granularity: &str, ids: impl IntoIterator<Item = String>, merge: MergeMode) -> InteractionWrite {
    let mut write = InteractionWrite::replace(DOMAIN, granularity, ids);
    write.merge = merge;
    write
}

/// ⌨️ The pixel one arrow step leads to from the selection's anchor (else its last pixel, else the origin), and the ids the step selects: the pixel itself, or the rectangle from the anchor when extending.
pub fn step(snapshot: &BitmapSnapshot, selection: Option<&DomainSelection>, dx: i64, dy: i64, extend: bool) -> Vec<String> {
    let pixels = selection.map(|selection| selection.ids.iter().filter_map(|id| parse_pixel(id)).collect::<Vec<_>>()).unwrap_or_default();
    let anchor = selection.and_then(|selection| selection.anchor_id.as_deref()).and_then(parse_pixel).or_else(|| pixels.first().copied());
    let Some(anchor) = anchor else { return vec![pixel_id(0, 0)] };
    let farthest = |value: fn(&BitmapPixel) -> u32, from: u32| pixels.iter().map(value).max_by_key(|other| other.abs_diff(from)).unwrap_or(from);
    let cursor = if extend { (farthest(|pixel| pixel.x, anchor.x), farthest(|pixel| pixel.y, anchor.y)) } else { (anchor.x, anchor.y) };
    let (width, height) = (snapshot.output.width, snapshot.output.height);
    let next = ((i64::from(cursor.0) + dx).clamp(0, i64::from(width) - 1), (i64::from(cursor.1) + dy).clamp(0, i64::from(height) - 1));
    if !extend {
        return vec![pixel_id(next.0 as u32, next.1 as u32)];
    }
    let mut ids = vec![pixel_id(anchor.x, anchor.y)];
    ids.extend(rectangle((i64::from(anchor.x), i64::from(anchor.y)), next, width, height).into_iter().filter(|cell| *cell != (anchor.x, anchor.y)).map(|(x, y)| pixel_id(x, y)));
    ids
}

/// 🕹️ The declaration of the domain: flat, click, additive click and rectangle.
pub fn definition() -> InteractionDefinition {
    let granularity = |id: &str, en: &'static str, de: &'static str, icon: &str| GranularityDefinition { id: id.into(), label: LocalizedLabel::native(en, de), icon_id: icon.into() };
    InteractionDefinition {
        id: DOMAIN.into(),
        label: LocalizedLabel::native("Pixels", "Pixel"),
        granularities: vec![
            granularity(GRANULARITY_PIXEL, "Output Pixel", "Ausgabepixel", "grid-3x3"),
            granularity(GRANULARITY_SAMPLE, "Sample Pixel", "Musterpixel", "image"),
            granularity(GRANULARITY_COLOR, "Colour", "Farbe", "palette"),
        ],
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Single, SelectionMode::Multiple], methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle], merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive], transitive: false, broadcast: false },
    }
}

/// 🧭️ Every addressable id, row-major per granularity; the framework validates selection writes against them.
pub fn topology(snapshot: &BitmapSnapshot) -> InteractionTopology {
    let node = |id: String, granularity: &str| TopologyNode { id, granularity: granularity.into(), parent: None };
    let pixels = (0..snapshot.output.height).flat_map(|y| (0..snapshot.output.width).map(move |x| (x, y))).map(|(x, y)| node(pixel_id(x, y), GRANULARITY_PIXEL));
    let samples = (0..snapshot.input.height).flat_map(|y| (0..snapshot.input.width).map(move |x| (x, y))).map(|(x, y)| node(sample_id(x, y), GRANULARITY_SAMPLE));
    let colors = (0..snapshot.input.palette.len() as u32).map(|index| node(color_id(index), GRANULARITY_COLOR));
    InteractionTopology { domains: [(DOMAIN.to_string(), DomainTopology { ordered: pixels.chain(samples).chain(colors).collect() })].into_iter().collect() }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
