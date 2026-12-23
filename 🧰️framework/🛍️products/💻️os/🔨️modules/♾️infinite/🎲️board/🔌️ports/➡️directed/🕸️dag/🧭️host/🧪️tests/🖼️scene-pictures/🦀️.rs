//! 🖼️ The whole board through the engine's own frame: every widget kind and node state, wired, in both languages and themes; at forty zooms no two texts or controls overlap, every text is 11 to 20 px inside its node, and picture sheets of the painted draw list with its rows on top are written as SVG when `SEMIO_CANVAS_PICTURES` names a folder.

use semio_framework_canvas::draw_list::{scene_draw_list_json, DrawListOptions};
use semio_framework_canvas::Scene;
use semio_framework_pack_json::{parse, to_dsl_value, JsonMemberPolicy};
use semio_framework_value::FromValue;
use semio_os_infinite_board_dag_graph::slider_overlay_state_json;
use semio_os_infinite_board_dag_host::{set_dimmed, DagHost};
use semio_os_infinite_board_dag_model::*;
use semio_os_infinite_board_engine::CanvasPalette;
use semio_os_infinite_directed_presentation::*;
use serde_json::Value;
use std::fmt::Write as _;

const FIXTURE: &str = include_str!("../../../🗃️model/🧫️fixtures/📐️layout-check/🔣️.json");
const SHEETS: [(&str, f64); 10] = [("far", 0.1), ("minimap", 0.25), ("overview", 0.5), ("compact", 0.7), ("fade", 0.8), ("normal-low", 0.86), ("normal", 1.1), ("detail-low", 1.56), ("detail", 2.0), ("micro", 3.0)];
const CELL: (f64, f64) = (260.0, 250.0);
const COLUMNS: usize = 5;
const STATES: [(&str, &str, &str); 7] = [("ok", "Done", "Fertig"), ("selected", "Selected", "Gewählt"), ("dimmed", "Preview off", "Vorschau aus"), ("queued", "Waiting", "Wartet"), ("computing", "Computing", "Rechnet"), ("error", "Failed", "Fehler"), ("blocked", "Blocked", "Blockiert")];
const ROUNDING_PX: f64 = 0.05;

fn text_of(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_string)
}

fn ports(value: &Value, key: &str) -> std::collections::BTreeMap<String, DagPortFacts> {
    value.get(key).and_then(Value::as_object).into_iter().flatten().map(|(port, facts)| {
        (port.clone(), DagPortFacts { name: text_of(facts, "name"), full_name: text_of(facts, "fullName"), short: text_of(facts, "short"), value: text_of(facts, "value"), value_is_typed_text: facts["typed"].as_bool().unwrap_or(false), item_count: facts["itemCount"].as_u64(), type_label: text_of(facts, "type"), cardinality: text_of(facts, "cardinality"), default: text_of(facts, "default") })
    }).collect()
}

fn facts_of(value: &Value) -> DagNodeFacts {
    let kind = |id: &str| [DagControlKind::Slider, DagControlKind::Toggle, DagControlKind::Text, DagControlKind::Choice, DagControlKind::Colour, DagControlKind::Date, DagControlKind::Button].into_iter().find(|kind| kind.id() == id).expect("control");
    DagNodeFacts {
        title: text_of(value, "title"),
        full_title: text_of(value, "fullTitle"),
        short_title: text_of(value, "shortTitle"),
        category: text_of(value, "category"),
        summary: text_of(value, "summary"),
        notice: text_of(value, "notice"),
        error: value.get("error").map(|error| DagErrorFact { message: text_of(error, "message").unwrap_or_default(), short: text_of(error, "short").unwrap_or_default(), persistent: error["persistent"].as_bool().unwrap_or(false) }),
        control: value.get("control").map(|control| DagControlFact { kind: kind(control["kind"].as_str().unwrap_or_default()), value: text_of(control, "value").unwrap_or_default() }),
        inputs: ports(value, "inputs"),
        outputs: ports(value, "outputs"),
        mode: text_of(value, "mode"),
        shape: text_of(value, "shape").map(|id| DagNodeShape::from_id(&id).expect("shape")),
        cluster: value.get("cluster").map(|cluster| DagClusterPicture { nodes: serde_json::from_value(cluster["nodes"].clone()).expect("cluster") }),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn hex(color: [f32; 4]) -> String {
    let encode = |linear: f32| {
        let linear = f64::from(linear);
        ((if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 }) * 255.0).round() as u8
    };
    format!("#{:02x}{:02x}{:02x}", encode(color[0]), encode(color[1]), encode(color[2]))
}

fn paint(color: &Value) -> (String, f64) {
    let channel = |at: usize| color[at].as_u64().unwrap_or(0);
    (format!("#{:02x}{:02x}{:02x}", channel(0), channel(1), channel(2)), channel(3) as f64 / 255.0)
}

fn path_of(verbs: &[Value]) -> String {
    let mut out = String::new();
    let mut at = 0;
    while at < verbs.len() {
        let (letter, count) = match verbs[at].as_u64() {
            Some(0) => ('M', 2),
            Some(1) => ('L', 2),
            Some(2) => ('Q', 4),
            Some(3) => ('C', 6),
            _ => ('Z', 0),
        };
        out.push(letter);
        for value in &verbs[at + 1..at + 1 + count] {
            write!(out, "{value} ").expect("write");
        }
        at += 1 + count;
    }
    out
}

fn element(shape: &Value, attributes: &str) -> String {
    let at = |index: usize| shape[index].as_f64().unwrap_or(0.0);
    match shape[0].as_str().unwrap_or_default() {
        "r" => format!("<rect x='{}' y='{}' width='{}' height='{}' {attributes}/>", at(1), at(2), at(3) - at(1), at(4) - at(2)),
        "rr" => format!("<rect x='{}' y='{}' width='{}' height='{}' rx='{}' {attributes}/>", at(1), at(2), at(3) - at(1), at(4) - at(2), at(5)),
        "ci" => format!("<circle cx='{}' cy='{}' r='{}' {attributes}/>", at(1), at(2), at(3)),
        "ln" => format!("<line x1='{}' y1='{}' x2='{}' y2='{}' {attributes}/>", at(1), at(2), at(3), at(4)),
        "cb" => format!("<path d='M{} {}C{} {} {} {} {} {}' {attributes}/>", at(1), at(2), at(3), at(4), at(5), at(6), at(7), at(8)),
        _ => format!("<path d='{}' {attributes}/>", path_of(shape[1].as_array().map_or(&[][..], Vec::as_slice))),
    }
}

fn matrix(transform: &Value) -> String {
    let values: Vec<String> = transform.as_array().into_iter().flatten().map(Value::to_string).collect();
    format!("matrix({})", values.join(" "))
}

fn draw_scene(out: &mut String, scene: &Scene) {
    let list: Value = serde_json::from_str(&scene_draw_list_json(scene, DrawListOptions::default())).expect("draw list");
    assert_eq!(list["truncated"], Value::Bool(false));
    for command in list["commands"].as_array().expect("commands") {
        match command[0].as_str().unwrap_or_default() {
            "f" => {
                let (color, alpha) = paint(&command[2]);
                writeln!(out, "{}", element(&command[4], &format!("fill='{color}' fill-opacity='{alpha}' transform='{}'", matrix(&command[3])))).expect("write");
            }
            "s" => {
                let (color, alpha) = paint(&command[6]);
                let dash: Vec<String> = command[4].as_array().into_iter().flatten().map(Value::to_string).collect();
                writeln!(out, "{}", element(&command[8], &format!("fill='none' stroke='{color}' stroke-opacity='{alpha}' stroke-width='{}' stroke-dasharray='{}' transform='{}'", command[1], dash.join(" "), matrix(&command[7])))).expect("write");
            }
            "pl" | "pc" => out.push_str("<g>\n"),
            "po" => out.push_str("</g>\n"),
            _ => {}
        }
    }
}

/// 🎚️ Stands in for the HTML slider the browser lays over the canvas, from the geometry the engine publishes for it.
fn draw_sliders(out: &mut String, host: &DagHost, size: (f64, f64)) {
    let ink = dag_node_label_fill(&host.viewport.canvas_theme, false, false, false, false).to_rgba8();
    let ink = format!("#{:02x}{:02x}{:02x}", ink.r, ink.g, ink.b);
    let state: Value = serde_json::from_str(&slider_overlay_state_json(&host.viewport, &host.graph).expect("sliders")).expect("state");
    let camera = |key: &str| state["camera"][key].as_f64().expect("camera");
    let zoom = camera("zoom");
    for slider in state["sliders"].as_array().expect("sliders") {
        let number = |key: &str| slider[key].as_f64().unwrap_or(0.0);
        let (x, y, w) = ((number("x") - camera("x")) * zoom + size.0 * 0.5, (number("y") - camera("y")) * zoom + size.1 * 0.5, number("w") * zoom);
        let share = (number("value") - number("min")) / (number("max") - number("min")).max(f64::EPSILON);
        let radius = (number("h") * zoom * 0.3).max(2.0);
        writeln!(out, "<g opacity='{}'><line x1='{:.1}' y1='{y:.1}' x2='{:.1}' y2='{y:.1}' stroke='{ink}' stroke-width='2' stroke-opacity='0.5'/><circle cx='{:.1}' cy='{y:.1}' r='{radius:.1}' fill='{ink}'/></g>", number("opacity"), x - w * 0.5, x + w * 0.5, x - w * 0.5 + w * share).expect("write");
    }
}

fn draw_rows(out: &mut String, host: &DagHost, size: (f64, f64), outlines: bool) {
    let theme = &host.viewport.canvas_theme;
    let ink = dag_node_label_fill(theme, false, false, false, false).to_rgba8();
    let ink = format!("#{:02x}{:02x}{:02x}", ink.r, ink.g, ink.b);
    let error = theme.node_stroke_error.to_rgba8();
    let error = format!("#{:02x}{:02x}{:02x}", error.r, error.g, error.b);
    let frame: Value = serde_json::from_str(&host.label_overlay_paint_state_json().expect("labels")).expect("frame");
    let camera = |key: &str| frame["camera"][key].as_f64().expect("camera");
    let (cx, cy, zoom) = (camera("x"), camera("y"), camera("zoom"));
    for row in frame["labels"].as_array().expect("labels") {
        let number = |key: &str| row[key].as_f64().unwrap_or(0.0);
        let (w, h, px) = (number("w"), number("h"), number("px"));
        let x = (number("x") - cx) * zoom + size.0 * 0.5;
        let y = (number("y") - cy) * zoom + size.1 * 0.5;
        let left = match row["align"].as_str() {
            Some("center") => x - w * 0.5,
            Some("right") => x - w,
            _ => x,
        };
        let color = if row["tone"] == "error" { error.as_str() } else { ink.as_str() };
        let strength = number("opacity") * if row["tone"] == "secondary" { 0.72 } else { 1.0 };
        let text = row["text"].as_str().unwrap_or_default();
        if row["role"] == "control" && !text.is_empty() {
            writeln!(out, "<text x='{:.1}' y='{:.1}' font-size='{px:.2}' text-anchor='middle' fill='{color}' fill-opacity='{strength}'>{}</text>", left + w * 0.5, y + px * 0.35, escape(text)).expect("write");
        } else if px > 0.0 && !text.is_empty() {
            writeln!(out, "<text x='{left:.1}' y='{:.1}' font-size='{px:.2}' textLength='{w:.2}' lengthAdjust='spacingAndGlyphs' fill='{color}' fill-opacity='{strength}'>{}</text>", y + px * 0.35, escape(text)).expect("write");
        } else if outlines && h > 0.0 {
            writeln!(out, "<rect x='{left:.1}' y='{:.1}' width='{w:.1}' height='{h:.1}' fill='none' stroke='#ff00ff' stroke-width='0.5' stroke-dasharray='2 2'/>", y - h * 0.5).expect("write");
        }
    }
}

struct Board {
    host: DagHost,
    world: (f64, f64),
}

fn board(locale: &str, palette: &ui_styling::BoardPalette) -> Board {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture");
    let cases = fixture["cases"].as_array().expect("cases");
    let mut nodes: Vec<DagNodeSpec> = Vec::new();
    let mut facts = Vec::new();
    let mut statuses = Vec::new();
    let node_of = |case: &Value| DagNodeSpec::from_value(to_dsl_value(&parse(&case["node"].to_string(), JsonMemberPolicy::Reject).expect("node json"))).expect("node");
    let place = |index: usize| ((index % COLUMNS) as f64 * CELL.0 + CELL.0 * 0.5, (index / COLUMNS) as f64 * CELL.1 + CELL.1 * 0.5);
    for (index, case) in cases.iter().enumerate() {
        let mut node = node_of(case);
        node.id = case["name"].as_str().expect("name").to_string();
        (node.x, node.y) = place(index);
        statuses.push((node.id.clone(), case["status"].as_str().unwrap_or("ok").to_string()));
        facts.push((node.id.clone(), facts_of(&case["facts"][locale])));
        nodes.push(node);
    }
    let first_state = cases.len().div_ceil(COLUMNS) * COLUMNS;
    let operator = cases.iter().find(|case| case["name"] == "operator").expect("operator");
    for (index, (state, en, de)) in STATES.iter().enumerate() {
        let mut node = node_of(operator);
        node.id = format!("state-{state}");
        (node.x, node.y) = place(first_state + index);
        let mut found = facts_of(&operator["facts"][locale]);
        let title = if locale == "de" { de } else { en };
        found.title = Some((*title).to_string());
        found.full_title = found.title.clone();
        statuses.push((node.id.clone(), (*state).to_string()));
        facts.push((node.id.clone(), found));
        nodes.push(node);
    }
    let mut edges = Vec::new();
    for pair in 0..nodes.len().saturating_sub(1) {
        let (from, to) = (&nodes[pair], &nodes[pair + 1]);
        let (Some(output), Some(input)) = (from.outputs().first(), to.inputs().first()) else {
            continue;
        };
        if pair % COLUMNS != COLUMNS - 1 {
            edges.push(DagHostSnapshotEdge { id: format!("wire-{pair}"), source: dag_endpoint(&from.id, &output.id), target: dag_endpoint(&to.id, &input.id), ..Default::default() });
        }
    }
    let world = (CELL.0 * COLUMNS as f64, CELL.1 * nodes.len().div_ceil(COLUMNS) as f64);
    let mut host = DagHost::from_host_snapshot_without_layout(DagHostSnapshot { schema: "dag.hostDocument".into(), camera: DagCamera { x: 0.0, y: 0.0, zoom: 1.0 }, nodes, edges });
    host.viewport.canvas_theme = CanvasPalette::from_board_palette(palette);
    host.minimap.minimap_widget_visible = false;
    host.graph.set_all_node_facts(facts);
    for (id, status) in &statuses {
        let kind = match status.as_str() {
            "computing" => DagNodeEvalStatusKind::Computing,
            "queued" => DagNodeEvalStatusKind::Queued,
            "error" => DagNodeEvalStatusKind::Error,
            "blocked" => DagNodeEvalStatusKind::Blocked,
            _ => continue,
        };
        let nid = host.graph.node_id_for_widget_id(id).expect("status node");
        host.paint.node_eval_status.insert(nid, kind);
    }
    set_dimmed(&mut host.graph, &mut host.paint, &["state-dimmed".to_string()]);
    host.graph.set_selection(&["state-selected".to_string()]);
    Board { host, world }
}

impl Board {
    fn frame_at(&mut self, zoom: f64) -> (u32, u32) {
        let size = ((self.world.0 * zoom).ceil() as u32, (self.world.1 * zoom).ceil() as u32);
        self.host.viewport.set_viewport(size.0, size.1, 1.0);
        self.host.graph.set_camera(self.world.0 * 0.5, self.world.1 * 0.5, zoom);
        size
    }
}

struct Placed {
    key: String,
    node: String,
    level: String,
    opacity: f64,
    area: [f64; 4],
}

fn meet(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[2] - ROUNDING_PX && a[2] > b[0] + ROUNDING_PX && a[1] < b[3] - ROUNDING_PX && a[3] > b[1] + ROUNDING_PX
}

fn judge(board: &Board, zoom: f64, size: (u32, u32), at: &str, failures: &mut Vec<String>) -> usize {
    let frame: Value = serde_json::from_str(&board.host.label_overlay_paint_state_json().expect("labels")).expect("frame");
    let camera = |key: &str| frame["camera"][key].as_f64().expect("camera");
    assert!((camera("zoom") - zoom).abs() < 1e-9, "zoom {zoom} held as {}", camera("zoom"));
    let screen = |x: f64, y: f64| ((x - camera("x")) * zoom + f64::from(size.0) * 0.5, (y - camera("y")) * zoom + f64::from(size.1) * 0.5);
    let nodes: std::collections::BTreeMap<&str, [f64; 4]> = board.host.graph.host_snapshot.nodes.iter().map(|node| {
        let ((x0, y0), (x1, y1)) = (screen(node.x - node.width * 0.5, node.y - node.height * 0.5), screen(node.x + node.width * 0.5, node.y + node.height * 0.5));
        (node.id.as_str(), [x0, y0, x1, y1])
    }).collect();
    let mut placed: Vec<Placed> = Vec::new();
    for row in frame["labels"].as_array().expect("labels") {
        let number = |key: &str| row[key].as_f64().unwrap_or(0.0);
        let written = |key: &str| row[key].as_str().unwrap_or_default().to_string();
        let (w, h, px, role, text) = (number("w"), number("h"), number("px"), written("role"), written("text"));
        let (x, y) = screen(number("x"), number("y"));
        let left = match row["align"].as_str() {
            Some("center") => x - w * 0.5,
            Some("right") => x - w,
            _ => x,
        };
        let found = Placed { key: written("key"), node: written("id"), level: written("level"), opacity: number("opacity"), area: [left, y - h * 0.5, left + w, y + h * 0.5] };
        let name = format!("{at} {} {text:?}", found.key);
        if matches!(role.as_str(), "title" | "port" | "value" | "type" | "summary" | "error" | "control") {
            if !(11.0..=20.0).contains(&px) {
                failures.push(format!("size {px}: {name}"));
            }
            if text.trim() == "…" || (text.is_empty() && role != "control") {
                failures.push(format!("empty: {name}"));
            }
        }
        let node = nodes[found.node.as_str()];
        if found.area[0] < node[0] - ROUNDING_PX || found.area[1] < node[1] - ROUNDING_PX || found.area[2] > node[2] + ROUNDING_PX || found.area[3] > node[3] + ROUNDING_PX {
            failures.push(format!("leaves node: {name} {:?} {node:?}", found.area));
        }
        if let Some(other) = placed.iter().find(|other| (other.opacity >= 1.0 || found.opacity >= 1.0 || other.level == found.level) && meet(other.area, found.area)) {
            failures.push(format!("overlaps {}: {name}", other.key));
        }
        placed.push(found);
    }
    if zoom >= 0.4 {
        for id in nodes.keys() {
            if !placed.iter().any(|row| row.node == *id) {
                failures.push(format!("nothing drawn for {id}: {at}"));
            }
        }
    }
    placed.len()
}

#[test]
fn the_whole_board_keeps_text_apart_at_forty_zooms() {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture");
    let zooms: Vec<f64> = serde_json::from_value(fixture["zooms"].clone()).expect("zooms");
    assert_eq!(zooms.len(), 40);
    let mut failures = Vec::new();
    let mut checked = 0;
    for locale in ["en", "de"] {
        for (theme, palette) in [("light", &ui_styling::BOARD_LIGHT), ("dark", &ui_styling::BOARD_DARK)] {
            let mut board = board(locale, palette);
            let nodes = &board.host.graph.host_snapshot.nodes;
            for (index, node) in nodes.iter().enumerate() {
                for other in &nodes[..index] {
                    assert!((node.x - other.x).abs() >= (node.width + other.width) * 0.5 || (node.y - other.y).abs() >= (node.height + other.height) * 0.5, "{} covers {}", node.id, other.id);
                }
            }
            let footprints: Vec<(f64, f64)> = nodes.iter().map(|node| (node.width, node.height)).collect();
            for &zoom in &zooms {
                let size = board.frame_at(zoom);
                checked += judge(&board, zoom, size, &format!("{locale} {theme} z{zoom}"), &mut failures);
                let mut scene = Scene::new();
                board.host.paint_scene(&mut scene, size.0, size.1, 1.0);
                let list: Value = serde_json::from_str(&scene_draw_list_json(&scene, DrawListOptions::default())).expect("draw list");
                assert_eq!(list["truncated"], Value::Bool(false), "{locale} {theme} z{zoom}");
            }
            assert_eq!(board.host.graph.host_snapshot.nodes.iter().map(|node| (node.width, node.height)).collect::<Vec<_>>(), footprints);
        }
    }
    println!("board check: {checked} rows judged, {} failures", failures.len());
    assert!(failures.is_empty(), "{} of {checked} rows fail:\n{}", failures.len(), failures.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
    assert!(checked > 10_000, "only {checked} rows");
}

#[test]
fn canvas_scene_picture_sheets() {
    let Ok(folder) = std::env::var("SEMIO_CANVAS_PICTURES") else {
        return;
    };
    let font = std::env::var("SEMIO_CANVAS_PICTURE_FONT").unwrap_or_default();
    let outlines = std::env::var_os("SEMIO_CANVAS_PICTURE_OUTLINES").is_some();
    std::fs::create_dir_all(&folder).expect("folder");
    for locale in ["en", "de"] {
        for (theme, palette) in [("light", &ui_styling::BOARD_LIGHT), ("dark", &ui_styling::BOARD_DARK)] {
            let mut board = board(locale, palette);
            let ground = board.host.viewport.canvas_theme.raster_clear.to_rgba8();
            for (name, zoom) in SHEETS {
                let size = board.frame_at(zoom);
                let mut out = format!("<svg xmlns='http://www.w3.org/2000/svg' width='{0}' height='{1}' viewBox='0 0 {0} {1}' font-family='CanvasLabel'>\n<style>@font-face{{font-family:CanvasLabel;src:url('file://{font}')}}</style>\n<rect width='100%' height='100%' fill='#{2:02x}{3:02x}{4:02x}'/>\n", size.0, size.1, ground.r, ground.g, ground.b);
                let mut scene = Scene::new();
                board.host.paint_scene(&mut scene, size.0, size.1, 1.0);
                draw_scene(&mut out, &scene);
                draw_sliders(&mut out, &board.host, (f64::from(size.0), f64::from(size.1)));
                draw_rows(&mut out, &board.host, (f64::from(size.0), f64::from(size.1)), outlines);
                out.push_str("</svg>\n");
                std::fs::write(format!("{folder}/{locale}-{theme}-{name}.svg"), out).expect("sheet");
            }
        }
    }
}
