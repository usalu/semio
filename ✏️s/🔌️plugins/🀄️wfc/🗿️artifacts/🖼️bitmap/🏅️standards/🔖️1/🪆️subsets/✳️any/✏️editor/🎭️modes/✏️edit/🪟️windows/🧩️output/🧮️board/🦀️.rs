//! 🧮️ The layers the output window lays over the painted pixels: what each open pixel can still become, what the search is touching and what is selected. Every state has its own shape, never a colour alone.

use semio_framework_pack_json::{array, object, Value};

/// 🔢️ Candidate counts are written only when a pixel is at least this many surface pixels wide.
const COUNT_MINIMUM_ZOOM: f64 = 18.0;
/// 🔢️ And only while this few pixels are open.
const COUNT_MAXIMUM_CELLS: usize = 1_024;

/// 🗝️ One mark of the output window: the layers that draw it, its shape and its meaning, English then German.
pub struct LegendRow {
    pub key: &'static str,
    pub layers: &'static [&'static str],
    pub shape: [&'static str; 2],
    pub meaning: [&'static str; 2],
}

/// 🗝️ Every mark the output window draws.
pub const LEGEND: &[LegendRow] = &[
    LegendRow { key: "empty", layers: &["out-extent"], shape: ["Dark pixel", "Dunkles Pixel"], meaning: ["Nothing decided and nothing painted here", "Hier ist nichts entschieden und nichts gemalt"] },
    LegendRow { key: "decided", layers: &["out-color"], shape: ["Pixel in a plain palette colour", "Pixel in reiner Palettenfarbe"], meaning: ["Decided", "Entschieden"] },
    LegendRow { key: "preview", layers: &[], shape: ["Plain colour without a small square", "Reine Farbe ohne kleines Quadrat"], meaning: ["Preview of the solve until you keep or pin it", "Vorschau der Lösung, bis Sie sie übernehmen oder anheften"] },
    LegendRow { key: "pinned", layers: &["out-pin"], shape: ["Small square in the middle", "Kleines Quadrat in der Mitte"], meaning: ["Pinned to that colour", "Auf diese Farbe angeheftet"] },
    LegendRow { key: "open", layers: &["out-blend", "out-hatch", "out-count"], shape: ["Mixed colour with stripes and a number", "Mischfarbe mit Streifen und Zahl"], meaning: ["Open: one stripe for two or three colours, a cross for more", "Offen: ein Streifen bei zwei oder drei Farben, ein Kreuz bei mehr"] },
    LegendRow { key: "restricted", layers: &["out-restricted"], shape: ["Small white diamond at the top right", "Kleine weiße Raute oben rechts"], meaning: ["Restricted to some colours", "Auf einige Farben eingeschränkt"] },
    LegendRow { key: "active", layers: &["out-active"], shape: ["Thick yellow frame", "Dicker gelber Rahmen"], meaning: ["The search is deciding this pixel", "Die Suche entscheidet gerade dieses Pixel"] },
    LegendRow { key: "wave", layers: &["out-wave"], shape: ["Dashed blue square", "Gestricheltes blaues Quadrat"], meaning: ["Colours were just narrowed", "Farben wurden gerade eingegrenzt"] },
    LegendRow { key: "backtrack", layers: &["out-backtrack"], shape: ["Orange corner at the bottom right", "Orange Ecke unten rechts"], meaning: ["A choice was just taken back", "Eine Wahl wurde gerade zurückgenommen"] },
    LegendRow { key: "tried", layers: &[], shape: ["Small pink square", "Kleines rosa Quadrat"], meaning: ["A colour tried here was taken back", "Eine hier versuchte Farbe wurde zurückgenommen"] },
    LegendRow { key: "conflict", layers: &["out-conflict", "out-contradiction"], shape: ["Red frame with a cross, or a red wash", "Roter Rahmen mit Kreuz oder rote Tönung"], meaning: ["Contradiction: the search ran out of colours", "Widerspruch: der Suche gingen die Farben aus"] },
    LegendRow { key: "linked", layers: &["out-linked"], shape: ["Dashed purple square", "Gestricheltes violettes Quadrat"], meaning: ["Comes from the selected sample pixel or colour", "Stammt vom gewählten Vorlagenpixel oder der Farbe"] },
    LegendRow { key: "selected", layers: &["out-selected"], shape: ["White frame", "Weißer Rahmen"], meaning: ["Selected", "Ausgewählt"] },
];

/// 🧩️ One output pixel: how many palette colours it can still take and their weighted blend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoardCell {
    pub colors: u8,
    pub rgb: [u8; 3],
}

/// 🗺️ Everything drawn over the painted pixels, as row-major pixel indices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Board {
    pub width: u32,
    pub height: u32,
    pub cells: Vec<Option<BoardCell>>,
    pub contradiction: Vec<u32>,
    pub active: Option<u32>,
    pub wave: Vec<u32>,
    pub backtrack: Vec<u32>,
    pub restricted: Vec<u32>,
    pub selected: Vec<u32>,
    pub linked: Vec<u32>,
}

fn point(kind: &str, x: f64, y: f64) -> Value {
    object([("kind".to_string(), Value::from(kind)), ("to".to_string(), array(vec![Value::from(x), Value::from(y)]))])
}

fn close() -> Value {
    object([("kind".to_string(), Value::from("close"))])
}

fn polygon(segments: &mut Vec<Value>, points: &[(f64, f64)]) {
    for (index, (x, y)) in points.iter().enumerate() {
        segments.push(point(if index == 0 { "move" } else { "line" }, *x, *y));
    }
    segments.push(close());
}

fn square(segments: &mut Vec<Value>, x: f64, y: f64, w: f64, h: f64) {
    polygon(segments, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]);
}

fn line(segments: &mut Vec<Value>, from: (f64, f64), to: (f64, f64)) {
    segments.push(point("move", from.0, from.1));
    segments.push(point("line", to.0, to.1));
}

fn rgba(color: [f64; 4]) -> Value {
    array(color.map(Value::from).to_vec())
}

fn filled(id: String, segments: Vec<Value>, color: [f64; 4]) -> Value {
    let fill = object([("kind".to_string(), Value::from("solid")), ("color".to_string(), rgba(color))]);
    object([("id".to_string(), Value::from(id.as_str())), ("kind".to_string(), Value::from("path")), ("segments".to_string(), array(segments)), ("fill".to_string(), fill)])
}

fn stroked(id: &str, segments: Vec<Value>, color: [f64; 4], width: f64, dash: &[f64]) -> Value {
    let stroke = object([
        ("color".to_string(), rgba(color)),
        ("width".to_string(), Value::from(width)),
        ("screenSpace".to_string(), Value::from(true)),
        ("dash".to_string(), array(dash.iter().map(|length| Value::from(*length)).collect::<Vec<_>>())),
    ]);
    object([("id".to_string(), Value::from(id)), ("kind".to_string(), Value::from("path")), ("segments".to_string(), array(segments)), ("stroke".to_string(), stroke)])
}

/// ✏️ A dark underline and a light line over it, so a mark stays readable on every pixel colour.
fn outlined(layers: &mut Vec<Value>, id: &str, segments: Vec<Value>, light: [f64; 4], width: f64, dash: &[f64]) {
    if segments.is_empty() {
        return;
    }
    layers.push(stroked(&format!("{id}-shadow"), segments.clone(), [0.0, 0.0, 0.0, 0.75], width + 2.0, dash));
    layers.push(stroked(id, segments, light, width, dash));
}

/// 🌈️ Open pixels painted with their blend, one path per quantised colour; a single candidate is its own colour.
fn blend_layers(board: &Board, layers: &mut Vec<Value>) {
    let mut groups: std::collections::BTreeMap<[u8; 3], Vec<Value>> = std::collections::BTreeMap::new();
    let width = board.width.max(1);
    for y in 0..board.height {
        let mut x = 0;
        while x < width {
            let key = |x: u32| board.cells.get((y * width + x) as usize).copied().flatten().filter(|cell| cell.colors > 0).map(|cell| cell.rgb.map(|channel| channel & 0xf0 | channel >> 4));
            let color = key(x);
            let mut run = 1;
            while x + run < width && key(x + run) == color {
                run += 1;
            }
            if let Some(color) = color {
                square(groups.entry(color).or_default(), f64::from(x), f64::from(y), f64::from(run), 1.0);
            }
            x += run;
        }
    }
    layers.extend(groups.into_iter().map(|([r, g, b], segments)| filled(format!("out-blend-{r:02x}{g:02x}{b:02x}"), segments, [f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0, 1.0])));
}

/// ▨️ The uncertainty cue: one diagonal for two or three candidates, a cross for more.
fn hatch_layers(board: &Board, layers: &mut Vec<Value>) {
    let mut segments = Vec::new();
    for (index, cell) in board.cells.iter().enumerate() {
        let Some(cell) = cell.filter(|cell| cell.colors > 1) else { continue };
        let (x, y) = (f64::from(index as u32 % board.width), f64::from(index as u32 / board.width));
        line(&mut segments, (x + 0.12, y + 0.88), (x + 0.88, y + 0.12));
        if cell.colors > 3 {
            line(&mut segments, (x + 0.12, y + 0.12), (x + 0.88, y + 0.88));
        }
    }
    outlined(layers, "out-hatch", segments, [1.0, 1.0, 1.0, 0.7], 1.0, &[]);
}

fn count_layers(board: &Board, zoom: f64, layers: &mut Vec<Value>) {
    let open: Vec<(usize, u8)> = board.cells.iter().enumerate().filter_map(|(index, cell)| cell.filter(|cell| cell.colors > 1).map(|cell| (index, cell.colors))).collect();
    if zoom < COUNT_MINIMUM_ZOOM || open.len() > COUNT_MAXIMUM_CELLS {
        return;
    }
    for (index, count) in open {
        let (x, y) = (index as u32 % board.width, index as u32 / board.width);
        let text = |content: String| object([("content".to_string(), Value::from(content.as_str())), ("size".to_string(), Value::from(0.42)), ("fontFamily".to_string(), Value::from("Share Tech Mono"))]);
        let chip = {
            let mut segments = Vec::new();
            square(&mut segments, f64::from(x) + 0.04, f64::from(y) + 0.04, 0.26 * count.to_string().len() as f64 + 0.08, 0.46);
            filled(format!("out-count-chip-{x}-{y}"), segments, [0.0, 0.0, 0.0, 0.75])
        };
        layers.push(chip);
        layers.push(object([
            ("id".to_string(), Value::from(format!("out-count-{x}-{y}").as_str())),
            ("kind".to_string(), Value::from("text")),
            ("x".to_string(), Value::from(f64::from(x) + 0.08)),
            ("y".to_string(), Value::from(f64::from(y) + 0.02)),
            ("text".to_string(), text(count.to_string())),
            ("fill".to_string(), object([("kind".to_string(), Value::from("solid")), ("color".to_string(), rgba([1.0, 1.0, 1.0, 1.0]))])),
        ]));
    }
}

fn marks(board: &Board, cells: &[u32], mark: impl Fn(&mut Vec<Value>, f64, f64)) -> Vec<Value> {
    let mut segments = Vec::new();
    let total = u64::from(board.width) * u64::from(board.height);
    for &index in cells.iter().filter(|index| u64::from(**index) < total) {
        mark(&mut segments, f64::from(index % board.width), f64::from(index / board.width));
    }
    segments
}

/// 🗺️ Every layer of the board, bottom to top: blend, uncertainty, counts, restrictions, search activity, links, selection.
pub fn board_layers(board: &Board, zoom: f64) -> Vec<Value> {
    let mut layers = Vec::new();
    if board.width == 0 {
        return layers;
    }
    blend_layers(board, &mut layers);
    hatch_layers(board, &mut layers);
    count_layers(board, zoom, &mut layers);
    let restricted = marks(board, &board.restricted, |segments, x, y| polygon(segments, &[(x + 0.78, y + 0.06), (x + 0.94, y + 0.22), (x + 0.78, y + 0.38), (x + 0.62, y + 0.22)]));
    if !restricted.is_empty() {
        layers.push(filled("out-restricted".to_string(), restricted.clone(), [1.0, 1.0, 1.0, 1.0]));
        layers.push(stroked("out-restricted-edge", restricted, [0.0, 0.0, 0.0, 1.0], 1.0, &[]));
    }
    outlined(&mut layers, "out-wave", marks(board, &board.wave, |segments, x, y| square(segments, x + 0.14, y + 0.14, 0.72, 0.72)), [0.55, 0.85, 1.0, 1.0], 1.0, &[3.0, 2.0]);
    let backtrack = marks(board, &board.backtrack, |segments, x, y| polygon(segments, &[(x + 0.5, y + 0.96), (x + 0.96, y + 0.5), (x + 0.96, y + 0.96)]));
    if !backtrack.is_empty() {
        layers.push(filled("out-backtrack".to_string(), backtrack.clone(), [1.0, 0.6, 0.1, 1.0]));
        layers.push(stroked("out-backtrack-edge", backtrack, [0.0, 0.0, 0.0, 1.0], 1.0, &[]));
    }
    outlined(&mut layers, "out-active", marks(board, board.active.as_slice(), |segments, x, y| square(segments, x, y, 1.0, 1.0)), [1.0, 0.95, 0.2, 1.0], 3.0, &[]);
    let crosses = marks(board, &board.contradiction, |segments, x, y| {
        square(segments, x, y, 1.0, 1.0);
        line(segments, (x + 0.15, y + 0.15), (x + 0.85, y + 0.85));
        line(segments, (x + 0.85, y + 0.15), (x + 0.15, y + 0.85));
    });
    outlined(&mut layers, "out-conflict", crosses, [1.0, 0.25, 0.25, 1.0], 3.0, &[]);
    outlined(&mut layers, "out-linked", marks(board, &board.linked, |segments, x, y| square(segments, x + 0.08, y + 0.08, 0.84, 0.84)), [0.9, 0.5, 1.0, 1.0], 1.0, &[2.0, 2.0]);
    outlined(&mut layers, "out-selected", marks(board, &board.selected, |segments, x, y| square(segments, x + 0.03, y + 0.03, 0.94, 0.94)), [1.0, 1.0, 1.0, 1.0], 2.0, &[]);
    layers
}

/// 🧵️ `extra` layers appended to a serialized layer list.
pub fn append_layers(mut layers: String, extra: Vec<Value>) -> String {
    if extra.is_empty() || !layers.ends_with(']') {
        return layers;
    }
    layers.pop();
    for layer in extra {
        if !layers.ends_with('[') {
            layers.push(',');
        }
        layers.push_str(&semio_framework_pack_json::to_string(&layer));
    }
    layers.push(']');
    layers
}
