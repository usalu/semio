//! 🎨️ Canvas layers of a nesting layout. Every state reads without colour: selection by a heavy outline with corner handles, a pin by a second inner outline and `[P]`, a hold by a dashed outline and `[H]`, a broken rule by hatching and `!`.

use super::*;
use semio_framework_pack_json::Value;
use semio_ui_locale::Locale;

/// 🖼️ Builds the shared 2D canvas surface from a completed scene.
pub fn canvas_surface(id: &str, scene: &semio_plugin::Canvas2dScene, name: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    semio_plugin::scene_surface(id, semio_ui_contract::SurfaceKind::Canvas2d, scene, name, None)
}

/// 🪡️ Provisional outline point and adjacent authored spans in layout coordinates.
#[derive(Clone, Debug)]
pub struct OutlineDraft {
    pub target: String,
    pub point: [f64; 2],
    pub paths: Vec<Vec<[f64; 2]>>,
}

/// 🏷️ What the viewing client adds on top of the document.
#[derive(Clone, Debug, Default)]
pub struct Marks<'a> {
    pub hover_geometry: Option<String>,
    pub selected: BTreeSet<Nest2dInstanceKey>,
    pub hovered: BTreeSet<String>,
    pub selected_ids: BTreeSet<String>,
    pub outline_draft: Option<OutlineDraft>,
    pub held: BTreeSet<Nest2dInstanceKey>,
    pub peer_held: BTreeSet<Nest2dInstanceKey>,
    pub drag: Option<[f64; 2]>,
    pub preview: Vec<Nest2dPlacement>,
    pub held_reservations: BTreeSet<Nest2dInstanceKey>,
    pub linear: Option<LinearPreview<'a>>,
    pub linear_plan: Option<&'a Nest2dLinearSnapshot>,
    pub linear_staged: Option<String>,
    pub linear_staged_origin: Option<[f64; 2]>,
    pub preview_faulty: BTreeSet<Nest2dInstanceKey>,
    pub projection: Option<Projection>,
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
    let scaled = value * 1000.0;
    if scaled.is_finite() { scaled.round() / 1000.0 + 0.0 } else { value }
}

impl Painter {
    fn point(&self, point: [f64; 2]) -> Option<String> {
        let at = self.fit.canvas(point);
        at.iter().all(|coordinate| coordinate.is_finite()).then(|| format!("[{},{}]", rounded(at[0]), rounded(at[1])))
    }

    fn path(&mut self, id: &str, rings: &[&[[f64; 2]]], closed: bool, ink: &str, width: f64, dash: &[f64], fill: Option<[f64; 4]>) {
        let mut segments = Vec::new();
        for ring in rings.iter().filter(|ring| !ring.is_empty()) {
            for (index, point) in ring.iter().enumerate() {
                let Some(at) = self.point(*point) else { return; };
                let kind = if index == 0 { "move" } else { "line" };
                segments.push(format!("{{\"kind\":\"{kind}\",\"to\":{at}}}"));
            }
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
        if at.iter().any(|coordinate| !coordinate.is_finite()) { return; }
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
    let back = |x: f64, y: f64| [x / 2.0 - y / 2.0, x / 2.0 + y / 2.0];
    let mut out = Vec::new();
    for index in 0..256 {
        let y = low + step * (index as f64 + 0.5);
        if !y.is_finite() || y >= high || out.len() >= 256 { break; }
        let mut crossings: Vec<f64> = (0..turned.len()).filter_map(|index| {
            let (a, b) = (turned[index], turned[(index + 1) % turned.len()]);
            ((a[1] > y) != (b[1] > y)).then(|| (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0])
        }).filter(|x| x.is_finite()).collect();
        crossings.sort_by(f64::total_cmp);
        out.extend(crossings.chunks_exact(2).take(256 - out.len()).map(|pair| [back(pair[0], y), back(pair[1], y)]));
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

struct StockRings {
    outline: Vec<[f64; 2]>,
    holes: Vec<Vec<[f64; 2]>>,
    zones: Vec<Vec<[f64; 2]>>,
}

fn paint_sheets(painter: &mut Painter, document: &Nest2dSnapshot, sheets: &[Sheet], marks: &Marks<'_>, locale: Locale) {
    let mut rings = BTreeMap::new();
    for sheet in sheets {
        let stock = &document.stock[sheet.stock];
        let local = rings.entry(sheet.stock).or_insert_with(|| StockRings {
            outline: stock_ring(stock),
            holes: stock.holes.iter().map(ring).collect(),
            zones: stock.zones.iter().map(|zone| ring(&zone.outline)).collect(),
        });
        let id = format!("stock:{}:{}", stock.id, sheet.copy);
        let moved = |ring: &[[f64; 2]]| -> Vec<[f64; 2]> { ring.iter().map(|p| [p[0] + sheet.offset[0], p[1] + sheet.offset[1]]).collect() };
        let target = format!("stock:{}", stock.id);
        let highlighted = marks.hovered.contains(&target) || marks.selected_ids.contains(&target);
        painter.path(&id, &[&moved(&local.outline)], true, if highlighted { "accent" } else { "foreground" }, if highlighted { 3.0 } else { 1.5 }, &[], None);
        if marks.handle && marks.selected_ids.contains(&target) && matches!(stock.outline, Nest2dStockOutline::Rectangle(_)) {
            let half = 4.0 / painter.fit.scale;
            for (axis, [x, y]) in stock_handles(sheet) {
                painter.path(&format!("{id}:resize:{axis}"), &[&[[x - half, y - half], [x + half, y - half], [x + half, y + half], [x - half, y + half]]], true, "accent", 1.5, &[], Some([0.0, 0.0, 0.0, 0.25]));
            }
        }
        let world = sheet.world();
        let label = stock.label.as_deref().filter(|label| !label.is_empty()).unwrap_or(&stock.id);
        let [x, y] = stock_heading(sheet, painter.fit.scale);
        let half = 4.0 / painter.fit.scale;
        painter.path(&format!("{id}:heading"), &[&[[x - half, y], [x, y + half], [x + half, y], [x, y - half]]], true, "accent", if highlighted { 2.0 } else { 1.0 }, &[], None);
        painter.text(&format!("{id}:label"), [x + 2.0 * half, y], &format!("{label} #{}", sheet.copy + 1), 11.0);
        let margin = stock.margin;
        if margin.left + margin.right + margin.bottom + margin.top > 0.0 && matches!(stock.outline, Nest2dStockOutline::Rectangle(_)) {
            let inner = [[world[0] + margin.left, world[1] + margin.bottom], [world[2] - margin.right, world[1] + margin.bottom], [world[2] - margin.right, world[3] - margin.top], [world[0] + margin.left, world[3] - margin.top]];
            painter.path(&format!("{id}:margin"), &[&inner], true, "muted", 1.0, &[1.0, 3.0], None);
        }
        for (index, hole) in local.holes.iter().enumerate() {
            let outline = moved(hole);
            painter.path(&format!("{id}:hole:{index}"), &[&outline], true, "foreground", 1.0, &[], None);
            painter.text(&format!("{id}:hole:{index}:label"), centre(&outline), say(locale, "Hole", "Loch"), 10.0);
        }
        for (zone, local) in stock.zones.iter().zip(&local.zones) {
            let outline = moved(local);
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

fn paint_linear(painter: &mut Painter, linear: &crate::schema::snapshot::Nest2dLinearSnapshot, marks: &Marks<'_>, moved_target: bool) {
    let target = "linear:target";
    let active = marks.selected_ids.contains(target) || marks.hovered.contains(target);
    painter.path(target, &[&linear.curve], false, if active { "accent" } else { "muted" }, if active { 3.0 } else { 1.5 }, &[4.0, 4.0], None);
    let placements = marks.linear.as_deref().map_or(&[][..], |result| result.placements.as_slice());
    let elements = visible_linear_elements(linear, placements);
    let draft_curve = marks.linear_plan.and_then(|plan| prepared_linear_curve(&plan.curve));
    let staged = marks.linear_staged.as_deref().and_then(super::interaction::parse_linear);
    for placement in placements {
        let key = (placement.instance.part_id.as_str(), placement.instance.copy);
        if staged == Some(key) { continue; }
        let Some(element) = elements.get(&key).copied().flatten() else { continue };
        let distance = element.pinned_distance.unwrap_or(placement.distance);
        let (angle, translation) = if let Some(curve) = draft_curve.as_ref().filter(|_| moved_target || distance != placement.distance) {
            let Some(pose) = linear_pose_at(curve, element, distance) else { continue };
            pose
        } else {
            (placement.angle, placement.translation)
        };
        let (sin, cos) = angle.sin_cos();
        let transform = |point: [f64; 2]| [cos * point[0] - sin * point[1] + translation[0], sin * point[0] + cos * point[1] + translation[1]];
        let line = [transform(element.start), transform(element.end)];
        let id = super::interaction::linear_id(&placement.instance.part_id, placement.instance.copy);
        let selected = marks.selected_ids.contains(&id);
        let active = selected || marks.hovered.contains(&id);
        painter.path(&id, &[&line], false, if active { "accent" } else { "foreground" }, if active { 5.0 } else { 3.0 }, if element.pinned_distance.is_some() { &[7.0, 3.0] } else { &[] }, None);
        if marks.labels || selected {
            painter.text(&format!("{id}:label"), line[0], &placement.instance.to_string(), 10.0);
        }
    }
    for marker in staging::markers(linear, marks.linear.as_deref(), &marks.selected_ids, marks.linear_staged.as_deref()) {
        let selected = marks.selected_ids.contains(&marker.id);
        let held = marks.linear_staged.as_deref() == Some(marker.id.as_str());
        let [dx, dy] = marks.drag.filter(|_| held).unwrap_or([0.0, 0.0]);
        let center = marks.linear_staged_origin.filter(|_| held).unwrap_or(marker.center);
        let [x, y] = [center[0] + dx, center[1] + dy];
        let h = marker.half;
        let outline = [[x-h, y-h], [x+h, y-h], [x+h, y+h], [x-h, y+h]];
        let ink = if selected || marks.hovered.contains(&marker.id) { "accent" } else if marker.status == staging::Status::Unplaced { "warning" } else { "muted" };
        let dash: &[f64] = if marker.status == staging::Status::Pinned { &[7.0, 3.0] } else { &[2.0, 3.0] };
        painter.path(&marker.id, &[&outline], true, ink, if selected { 2.5 } else { 1.5 }, dash, None);
        let status = match marker.status { staging::Status::Pending => "…", staging::Status::Unplaced => "!", staging::Status::Pinned => "P" };
        painter.text(&format!("{}:status", marker.id), [x, y], status, 10.0);
        if selected || marks.labels { painter.text(&format!("{}:label", marker.id), [x, y-h], &marker.id, 10.0); }
    }
    if marks.handle {
        if let Some([x, y]) = linear_target_grip(&linear.curve, painter.fit.scale) {
            let half = 4.0 / painter.fit.scale;
            painter.path("linear:target:grip-leader", &[&[linear.curve[0], [x, y]]], false, "accent", 1.0, &[2.0, 3.0], None);
            painter.path("linear:target:grip", &[&[[x - half, y], [x, y + half], [x + half, y], [x, y - half]]], true, "accent", 2.0, &[], Some([0.0, 0.0, 0.0, 0.25]));
        }
    }
    if marks.handle {
        if let Some([x, y]) = linear_target_move_grip(&linear.curve, painter.fit.scale) {
            let half = 4.0 / painter.fit.scale;
            painter.path("linear:target:move-leader", &[&[linear.curve[0], [x, y]]], false, "accent", 1.0, &[2.0, 3.0], None);
            painter.path("linear:target:move", &[&[[x - half, y], [x + half, y]], &[[x, y - half], [x, y + half]]], false, "accent", 2.0, &[], None);
        }
    }
    if marks.handle && marks.selected_ids.contains(target) {
        let half = 4.0 / painter.fit.scale;
        for (index, &[x, y]) in linear.curve.iter().enumerate() {
            painter.path(&format!("linear:vertex:{index}"), &[&[[x - half, y - half], [x + half, y - half], [x + half, y + half], [x - half, y + half]]], true, "accent", 1.5, &[], Some([0.0, 0.0, 0.0, 0.25]));
        }
    }
}

/// 🎨️ The layers JSON of a document with a client's marks.
pub fn layers(document: &Nest2dSnapshot, marks: &Marks<'_>, locale: Locale) -> String {
    let linear = marks.linear_plan.or(document.rules.linear.as_ref());
    let displayed = if linear.is_some() {
        std::borrow::Cow::Borrowed(document.placements.as_slice())
    } else {
        preview_placements(document, &marks.preview, &marks.held, &marks.held_reservations)
    };
    let projected;
    let projection = match &marks.projection {
        Some(held) => held,
        None => {
            projected = linear.map_or_else(|| project_displayed(document, &displayed), |plan| project_linear(&plan.curve));
            &projected
        }
    };
    let mut painter = Painter { fit: projection.fit, layers: Vec::new() };
    if let Some(revision) = &marks.hover_geometry {
        painter.layers.push(format!(r#"{{"id":"nest-hover-geometry","role":"meta","hoverGeometry":{}}}"#, quoted(revision)));
    }
    if let Some(linear) = linear {
        let moved_target = marks.linear_plan.is_some() && document.rules.linear.as_ref().is_some_and(|authored| authored.curve != linear.curve);
        paint_linear(&mut painter, linear, marks, moved_target);
        return format!("[{}]", painter.layers.join(","));
    }
    let all = &projection.sheets;
    paint_sheets(&mut painter, document, all, marks, locale);
    let broken = violating(&violations_for_rows(document, &displayed));
    let mut shapes = ShapeProjection::new(document, all);
    let turns: BTreeMap<_, _> = marks.turned.iter().map(|row| ((row.part_id.as_str(), row.copy), row)).collect();
    let mut selection_bounds = BoundsAccumulator::new();
    for row in displayed.iter() {
        let Some(mut shape) = turns.get(&(row.part_id.as_str(), row.copy)).and_then(|turned| shapes.shape(turned)).or_else(|| shapes.shape(row)) else { continue };
        let held = marks.held.contains(&shape.key);
        if let Some([dx, dy]) = marks.drag.filter(|_| held) {
            let shift = |ring: &mut Vec<[f64; 2]>| ring.iter_mut().for_each(|p| *p = [p[0] + dx, p[1] + dy]);
            shift(&mut shape.outline);
            shape.holes.iter_mut().for_each(shift);
        }
        let id = instance_target_id(&shape.key);
        let selected = marks.selected.contains(&shape.key);
        if selected && marks.handle { selection_bounds.extend(&shape.outline); }
        let held = held || marks.peer_held.contains(&shape.key);
        let dash: &[f64] = if held { &[6.0, 4.0] } else { &[] };
        let rings: Vec<&[[f64; 2]]> = std::iter::once(shape.outline.as_slice()).chain(shape.holes.iter().map(Vec::as_slice)).collect();
        let ink = if broken.contains(&shape.key) { "danger" } else if selected || marks.hovered.contains(&super::interaction::copy_id(&shape.key.part_id, shape.key.copy)) { "accent" } else { "foreground" };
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
    if let Some(bounds) = selection_bounds.finish() {
        let handle = rotate_handle_from_bounds(bounds, painter.fit.scale);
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
    let authored_pins: BTreeSet<_> = document.placements.iter().filter(|row| row.pinned).map(|row| (row.part_id.as_str(), row.copy)).collect();
    for placement in &marks.preview {
        if authored_pins.contains(&(placement.part_id.as_str(), placement.copy)) || marks.held.contains(&placement.key()) || (document.waiting_reservations.binary_search(&placement.key()).is_ok() && !marks.held_reservations.contains(&placement.key())) { continue; }
        let Some(shape) = shapes.shape(placement) else { continue };
        let faulty = marks.preview_faulty.contains(&shape.key);
        let selected = marks.selected.contains(&shape.key) || marks.hovered.contains(&super::interaction::copy_id(&shape.key.part_id, shape.key.copy));
        let rings: Vec<&[[f64; 2]]> = std::iter::once(shape.outline.as_slice()).chain(shape.holes.iter().map(Vec::as_slice)).collect();
        painter.path(&format!("preview:{}", shape.key), &rings, true, if faulty { "danger" } else if selected { "accent" } else { "info" }, if selected { 3.0 } else { 1.5 }, &[2.0, 2.0], None);
        if faulty {
            painter.text(&format!("preview:{}:broken", shape.key), centre(&shape.outline), "!", 10.0);
        }
    }
    if marks.handle {
        if let Some((stock, selected, points)) = stock_outline_points(document, all, marks.selected_ids.iter().map(String::as_str)) {
            for handle in points.handles {
                let target = contour_handles::target_id(stock, handle.anchor);
                let is_selected = selected == Some(handle.anchor);
                let active = is_selected || marks.hovered.contains(&target);
                let half = (if active { 5.0 } else { 3.5 }) / painter.fit.scale;
                let draft = marks.outline_draft.as_ref().filter(|draft| draft.target == target);
                let [x, y] = draft.map_or(handle.position, |draft| draft.point);
                if let Some(draft) = draft {
                    for (index, path) in draft.paths.iter().enumerate() {
                        painter.path(&format!("{target}:draft:{index}"), &[path.as_slice()], false, "info", 2.0, &[3.0, 2.0], None);
                    }
                }
                let diamond = [[x - half, y], [x, y + half], [x + half, y], [x, y - half]];
                painter.path(&target, &[&diamond], true, "accent", if active { 2.5 } else { 1.0 }, &[], Some([0.0, 0.0, 0.0, 0.5]));
                if is_selected {
                    painter.text(&format!("{target}:label"), [x + half * 2.0, y + half], &(u64::from(handle.anchor) + 1).to_string(), 10.0);
                }
            }
        }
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


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_meta_carries_the_pointer_geometry_witness() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../✏️editor/🧪️tests/🧫️fixtures/hover-geometry.json")).unwrap();
        let revision = fixture[0]["digest"].as_str().unwrap();
        let document = Nest2dSnapshot::default();
        let marks = Marks { hover_geometry: Some(revision.into()), ..Default::default() };
        let output: serde_json::Value = serde_json::from_str(&layers(&document, &marks, Locale::En)).unwrap();
        let metadata: Vec<_> = output.as_array().unwrap().iter().filter(|row| row["role"] == "meta").collect();
        assert_eq!(metadata.len(), 1);
        assert_eq!(metadata[0]["id"], "nest-hover-geometry");
        assert_eq!(metadata[0]["hoverGeometry"], revision);
        let viewer: serde_json::Value = serde_json::from_str(&layers(&document, &Marks::default(), Locale::En)).unwrap();
        assert!(viewer.as_array().unwrap().iter().all(|row| row.get("hoverGeometry").is_none()));
    }

    #[test]
    fn paint_keeps_finite_layers_and_limits_hatch_output() {
        let case: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/finite-paint.json")).unwrap();
        let value = |field| case[field].as_f64().unwrap();
        let mut painter = Painter { fit: Fit { scale: value("scale"), offset: [0.0; 2] }, layers: Vec::new() };
        painter.path("overflow", &[&[[value("overflowX"), 0.0], [4.0, 0.0]]], false, "accent", 1.0, &[], None);
        painter.text("overflow-text", [value("overflowX"), 0.0], "overflow", 10.0);
        painter.path("finite", &[&[[value("finiteX"), 0.0], [4.0, 0.0]]], false, "accent", 1.0, &[], None);
        let [finite] = painter.layers.as_slice() else { panic!("expected only the finite layer"); };
        let layer: serde_json::Value = serde_json::from_str(finite).unwrap();
        assert_eq!(layer["id"], "finite");
        assert!((layer["segments"][0]["to"][0].as_f64().unwrap() / (value("finiteX") * value("scale")) - 1.0).abs() < 1e-12);
        let side = value("hatchSide");
        let strokes = hatch(&[[0.0, 0.0], [side, 0.0], [side, side], [0.0, side]], value("hatchStep"));
        assert_eq!(strokes.len() as u64, case["maxHatches"].as_u64().unwrap());
        assert!(strokes.iter().flatten().flatten().all(|coordinate| coordinate.is_finite()));
    }
}
