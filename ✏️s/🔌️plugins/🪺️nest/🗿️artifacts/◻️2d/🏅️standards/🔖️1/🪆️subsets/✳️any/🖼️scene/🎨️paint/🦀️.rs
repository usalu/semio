//! 🎨️ Canvas layers of a nesting layout. Every state reads without colour: selection by a heavy outline with corner handles, a pin by a second inner outline and `[P]`, a hold by a dashed outline and `[H]`, a broken rule by hatching and `!`.

use super::*;
use crate::inferences::conversion::{engine_contour, stock_contour};
use semio_framework_pack_json::Value;
use semio_ui_locale::Locale;

/// 🏷️ What the viewing client adds on top of the document.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    pub selected: BTreeSet<Nest2dInstanceKey>,
    pub held: BTreeSet<Nest2dInstanceKey>,
    pub peer_held: BTreeSet<Nest2dInstanceKey>,
    pub drag: Option<[f64; 2]>,
    pub preview: Vec<Nest2dPlacement>,
    pub measure: Vec<[f64; 2]>,
    pub labels: bool,
    pub handle: bool,
    pub turned: Vec<Nest2dPlacement>,
    pub drop: Option<[f64; 2]>,
}

struct Painter {
    fit: Fit,
    layers: Vec<String>,
}

fn quoted(text: &str) -> String {
    semio_framework_pack_json::to_string(&Value::String(text.into()))
}

fn rounded(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0 + 0.0
}

impl Painter {
    fn point(&self, point: [f64; 2]) -> String {
        let at = self.fit.canvas(point);
        format!("[{},{}]", rounded(at[0]), rounded(at[1]))
    }

    fn path(&mut self, id: &str, rings: &[&[[f64; 2]]], closed: bool, ink: &str, width: f64, dash: &[f64], fill: Option<[f64; 4]>) {
        let mut segments = Vec::new();
        for ring in rings.iter().filter(|ring| !ring.is_empty()) {
            segments.push(format!("{{\"kind\":\"move\",\"to\":{}}}", self.point(ring[0])));
            segments.extend(ring[1..].iter().map(|point| format!("{{\"kind\":\"line\",\"to\":{}}}", self.point(*point))));
            if closed {
                segments.push("{\"kind\":\"close\"}".into());
            }
        }
        let fill = fill.map_or_else(|| "null".into(), |c| format!("{{\"color\":[{},{},{},{}]}}", c[0], c[1], c[2], c[3]));
        let dash = dash.iter().map(f64::to_string).collect::<Vec<_>>().join(",");
        self.layers.push(format!("{{\"id\":{},\"role\":\"overlay\",\"kind\":\"path\",\"segments\":[{}],\"fill\":{fill},\"stroke\":{{\"ink\":{{\"role\":\"{ink}\"}},\"width\":{width},\"dash\":[{dash}],\"screenSpace\":true}}}}", quoted(id), segments.join(",")));
    }

    fn text(&mut self, id: &str, at: [f64; 2], content: &str, size: f64) {
        let at = self.fit.canvas(at);
        self.layers.push(format!("{{\"id\":{},\"role\":\"overlay\",\"kind\":\"text\",\"x\":{},\"y\":{},\"fill\":{{\"ink\":{{\"role\":\"foreground\"}}}},\"text\":{{\"content\":{},\"size\":{size},\"fontFamily\":\"Share Tech Mono\"}}}}", quoted(id), rounded(at[0]), rounded(at[1]), quoted(content)));
    }

    fn hatch(&mut self, id: &str, ring: &[[f64; 2]], ink: &str) {
        let strokes = hatch(ring, 6.0 / self.fit.scale);
        let lines: Vec<&[[f64; 2]]> = strokes.iter().map(|stroke| stroke.as_slice()).collect();
        if !lines.is_empty() {
            self.path(id, &lines, false, ink, 1.0, &[], None);
        }
    }
}

/// 🪚️ Diagonal strokes `spacing` apart, clipped to a ring.
pub fn hatch(ring: &[[f64; 2]], spacing: f64) -> Vec<[[f64; 2]; 2]> {
    if ring.len() < 3 || !(spacing > 0.0) {
        return Vec::new();
    }
    let turned: Vec<[f64; 2]> = ring.iter().map(|p| [p[0] + p[1], p[1] - p[0]]).collect();
    let [_, low, _, high] = bounds(&turned);
    let step = spacing * std::f64::consts::SQRT_2;
    let back = |x: f64, y: f64| [(x - y) / 2.0, (x + y) / 2.0];
    let mut out = Vec::new();
    let mut y = low + step / 2.0;
    while y < high && out.len() < 256 {
        let mut crossings: Vec<f64> = (0..turned.len()).filter_map(|index| {
            let (a, b) = (turned[index], turned[(index + 1) % turned.len()]);
            ((a[1] > y) != (b[1] > y)).then(|| (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0])
        }).collect();
        crossings.sort_by(f64::total_cmp);
        out.extend(crossings.chunks_exact(2).map(|pair| [back(pair[0], y), back(pair[1], y)]));
        y += step;
    }
    out
}

fn shrunk(ring: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    let [x0, y0, x1, y1] = bounds(ring);
    let centre = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
    let factor = |extent: f64| if extent > 2.0 * by { 1.0 - 2.0 * by / extent } else { 1.0 };
    ring.iter().map(|p| [centre[0] + (p[0] - centre[0]) * factor(x1 - x0), centre[1] + (p[1] - centre[1]) * factor(y1 - y0)]).collect()
}

fn centre(ring: &[[f64; 2]]) -> [f64; 2] {
    let [x0, y0, x1, y1] = bounds(ring);
    [(x0 + x1) / 2.0, (y0 + y1) / 2.0]
}

fn say(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    semio_plugin::surface_name(locale, en, de)
}

fn paint_sheets(painter: &mut Painter, document: &Nest2dSnapshot, locale: Locale) {
    for sheet in sheets(document) {
        let stock = &document.stock[sheet.stock];
        let id = format!("stock:{}:{}", stock.id, sheet.copy);
        let moved = |ring: Vec<[f64; 2]>| -> Vec<[f64; 2]> { ring.into_iter().map(|p| [p[0] + sheet.offset[0], p[1] + sheet.offset[1]]).collect() };
        painter.path(&id, &[&moved(ring(&stock_contour(stock)))], true, "foreground", 1.5, &[], None);
        let world = sheet.world();
        let label = stock.label.as_deref().filter(|label| !label.is_empty()).unwrap_or(&stock.id);
        painter.text(&format!("{id}:label"), [world[0], world[3] + 10.0 / painter.fit.scale], &format!("{label} #{}", sheet.copy + 1), 11.0);
        let margin = stock.margin;
        if margin.left + margin.right + margin.bottom + margin.top > 0.0 && matches!(stock.outline, Nest2dStockOutline::Rectangle(_)) {
            let inner = [[world[0] + margin.left, world[1] + margin.bottom], [world[2] - margin.right, world[1] + margin.bottom], [world[2] - margin.right, world[3] - margin.top], [world[0] + margin.left, world[3] - margin.top]];
            painter.path(&format!("{id}:margin"), &[&inner], true, "muted", 1.0, &[1.0, 3.0], None);
        }
        for (index, hole) in stock.holes.iter().enumerate() {
            let outline = moved(ring(&engine_contour(hole)));
            painter.path(&format!("{id}:hole:{index}"), &[&outline], true, "foreground", 1.0, &[], None);
            painter.text(&format!("{id}:hole:{index}:label"), centre(&outline), say(locale, "Hole", "Loch"), 10.0);
        }
        for zone in &stock.zones {
            let outline = moved(ring(&engine_contour(&zone.outline)));
            let zone_id = format!("{id}:zone:{}", zone.id);
            match zone.kind {
                Nest2dZoneKind::Defect => {
                    painter.path(&zone_id, &[&outline], true, "warning", 1.0, &[], None);
                    painter.hatch(&format!("{zone_id}:hatch"), &outline, "warning");
                    painter.text(&format!("{zone_id}:label"), centre(&outline), say(locale, "Defect", "Fehlstelle"), 10.0);
                }
                Nest2dZoneKind::Quality(quality) => {
                    painter.path(&zone_id, &[&outline], true, "info", 1.0, &[8.0, 3.0, 2.0, 3.0], None);
                    painter.text(&format!("{zone_id}:label"), centre(&outline), &format!("{} {}", say(locale, "Grade", "Güte"), quality.grade), 10.0);
                }
            }
        }
    }
}

/// 🎨️ The layers JSON of a document with a client's marks.
pub fn layers(document: &Nest2dSnapshot, marks: &Marks, locale: Locale) -> String {
    let mut painter = Painter { fit: fit(document), layers: Vec::new() };
    paint_sheets(&mut painter, document, locale);
    let broken = violating(&violations(document));
    let all = sheets(document);
    let drawn: Vec<Shape> = shapes(document)
        .into_iter()
        .map(|shape| {
            marks.turned.iter().find(|row| row.key() == shape.key).and_then(|row| shape_of(document, row, sheet_of(document, &all, row)?.offset)).unwrap_or(shape)
        })
        .collect();
    let handle = if marks.handle { rotate_handle(&drawn, &marks.selected, painter.fit.scale) } else { None };
    for mut shape in drawn {
        let held = marks.held.contains(&shape.key);
        let dragged = marks.drag.filter(|_| held);
        if let Some([dx, dy]) = dragged {
            let shift = |ring: &mut Vec<[f64; 2]>| ring.iter_mut().for_each(|p| *p = [p[0] + dx, p[1] + dy]);
            shift(&mut shape.outline);
            shape.holes.iter_mut().for_each(shift);
        }
        let id = instance_target_id(&shape.key);
        let selected = marks.selected.contains(&shape.key);
        let held = held || marks.peer_held.contains(&shape.key);
        let dash: &[f64] = if held { &[6.0, 4.0] } else { &[] };
        let rings: Vec<&[[f64; 2]]> = std::iter::once(shape.outline.as_slice()).chain(shape.holes.iter().map(Vec::as_slice)).collect();
        let ink = if broken.contains(&shape.key) { "danger" } else if selected { "accent" } else { "foreground" };
        painter.path(&id, &rings, true, ink, if selected { 3.0 } else { 1.0 }, dash, Some([128.0 / 255.0, 128.0 / 255.0, 128.0 / 255.0, 0.18]));
        if shape.pinned {
            painter.path(&format!("{id}:pin"), &[&shrunk(&shape.outline, 4.0 / painter.fit.scale)], true, ink, 1.0, &[], None);
        }
        if broken.contains(&shape.key) {
            painter.hatch(&format!("{id}:broken"), &shape.outline, "danger");
        }
        if selected {
            let [x0, y0, x1, y1] = bounds(&shape.outline);
            let half = 3.0 / painter.fit.scale;
            for (index, [x, y]) in [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].into_iter().enumerate() {
                painter.path(&format!("{id}:handle:{index}"), &[&[[x - half, y - half], [x + half, y - half], [x + half, y + half], [x - half, y + half]]], true, "accent", 1.0, &[], None);
            }
        }
        let mut flags = String::new();
        if shape.pinned {
            flags.push_str(" [P]");
        }
        if held {
            flags.push_str(" [H]");
        }
        if broken.contains(&shape.key) {
            flags.push_str(" !");
        }
        if marks.labels {
            let part = &document.parts[shape.part];
            flags = format!("{} {}{flags}", part.label.as_deref().filter(|label| !label.is_empty()).unwrap_or(&part.id), shape.key.copy + 1);
        }
        if !flags.is_empty() {
            painter.text(&format!("{id}:label"), centre(&shape.outline), flags.trim(), 10.0);
        }
    }
    if let Some(handle) = handle {
        let radius = HANDLE_RISE / 6.0 / painter.fit.scale;
        let knob: Vec<[f64; 2]> = (0..12).map(|step| {
            let (sin, cos) = (std::f64::consts::TAU * f64::from(step) / 12.0).sin_cos();
            [handle.knob[0] + radius * cos, handle.knob[1] + radius * sin]
        }).collect();
        painter.path("rotate-handle:stem", &[&[handle.top, handle.knob]], false, "accent", 1.0, &[], None);
        painter.path("rotate-handle:knob", &[&knob], true, "accent", 2.0, &[], None);
    }
    if let Some(at) = marks.drop {
        let arm = 8.0 / painter.fit.scale;
        painter.path("drop", &[&[[at[0] - arm, at[1]], [at[0] + arm, at[1]]], &[[at[0], at[1] - arm], [at[0], at[1] + arm]]], false, "accent", 2.0, &[4.0, 2.0], None);
        painter.text("drop:label", [at[0] + arm, at[1] + arm], say(locale, "Drop here", "Hier ablegen"), 10.0);
    }
    for placement in &marks.preview {
        let Some(shape) = sheet_of(document, &all, placement).and_then(|sheet| shape_of(document, placement, sheet.offset)) else { continue };
        painter.path(&format!("preview:{}", shape.key), &[&shape.outline], true, "info", 1.5, &[2.0, 2.0], None);
    }
    if let [start, rest @ ..] = marks.measure.as_slice() {
        let end = rest.first().copied().unwrap_or(*start);
        let tick = 5.0 / painter.fit.scale;
        painter.path("measure", &[&[*start, end]], false, "accent", 2.0, &[], None);
        for (name, at) in [("measure:start", *start), ("measure:end", end)] {
            painter.path(name, &[&[[at[0] - tick, at[1]], [at[0] + tick, at[1]]], &[[at[0], at[1] - tick], [at[0], at[1] + tick]]], false, "accent", 1.0, &[], None);
        }
        let length = (end[0] - start[0]).hypot(end[1] - start[1]);
        painter.text("measure:label", [(start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0], &format!("{length:.1} mm"), 12.0);
    }
    format!("[{}]", painter.layers.join(","))
}

fn instance_target_id(key: &Nest2dInstanceKey) -> String {
    format!("part-instance:{key}")
}
