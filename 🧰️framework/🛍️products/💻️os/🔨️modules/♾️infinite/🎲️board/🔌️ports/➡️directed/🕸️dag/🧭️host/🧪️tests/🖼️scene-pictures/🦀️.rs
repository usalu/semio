//! 🖼️ Picture sheets of the engine's own scene with its rows on top: every widget kind at every level in both themes, written as SVG when `SEMIO_CANVAS_PICTURES` names a folder.

use semio_framework_canvas::draw_list::{scene_draw_list_json, DrawListOptions};
use semio_framework_canvas::Scene;
use semio_framework_pack_json::{parse, to_dsl_value, JsonMemberPolicy};
use semio_framework_value::FromValue;
use semio_os_infinite_board_dag_host::{set_computing_progress, DagHost};
use semio_os_infinite_board_dag_model::*;
use semio_os_infinite_board_engine::CanvasPalette;
use semio_os_infinite_directed_presentation::*;
use serde_json::Value;
use std::fmt::Write as _;

const FIXTURE: &str = include_str!("../../../🗃️model/🧫️fixtures/📐️layout-check/🔣️.json");
const ZOOMS: [(&str, f64); 6] = [("minimap", 0.25), ("overview", 0.5), ("compact", 0.7), ("normal", 1.0), ("detail", 2.0), ("micro", 3.0)];
const CELL: (f64, f64) = (260.0, 220.0);
const COLUMNS: usize = 5;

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
        error: value.get("error").map(|error| DagErrorFact { message: text_of(error, "message").unwrap_or_default(), short: text_of(error, "short").unwrap_or_default(), persistent: error["persistent"].as_bool().unwrap_or(false) }),
        control: value.get("control").map(|control| DagControlFact { kind: kind(control["kind"].as_str().unwrap_or_default()), value: text_of(control, "value").unwrap_or_default() }),
        inputs: ports(value, "inputs"),
        outputs: ports(value, "outputs"),
        mode: text_of(value, "mode"),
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

fn draw_rows(out: &mut String, host: &DagHost, size: (f64, f64)) {
    let theme = &host.viewport.canvas_theme;
    let ink = dag_node_label_fill(theme, false, false, false, false).to_rgba8();
    let ink = format!("#{:02x}{:02x}{:02x}", ink.r, ink.g, ink.b);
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
        let color = if row["tone"] == "error" { "#c0392b" } else { &ink };
        let text = row["text"].as_str().unwrap_or_default();
        let role = row["role"].as_str().unwrap_or_default();
        if px > 0.0 && !text.is_empty() {
            writeln!(out, "<text x='{left:.1}' y='{:.1}' font-size='{px:.2}' textLength='{w:.2}' lengthAdjust='spacingAndGlyphs' fill='{color}' fill-opacity='{}'>{}</text>", y + px * 0.35, number("opacity"), escape(text)).expect("write");
        } else {
            writeln!(out, "<rect x='{left:.1}' y='{:.1}' width='{w:.1}' height='{h:.1}' fill='none' stroke='{color}' stroke-dasharray='3 2'/>", y - h * 0.5).expect("write");
            if role != "control" {
                writeln!(out, "<text x='{:.1}' y='{:.1}' font-size='8' text-anchor='middle' fill='{color}'>{}</text>", left + w * 0.5, y + 3.0, escape(text)).expect("write");
            }
        }
    }
}

#[test]
fn canvas_scene_picture_sheets() {
    let Ok(folder) = std::env::var("SEMIO_CANVAS_PICTURES") else {
        return;
    };
    let font = std::env::var("SEMIO_CANVAS_PICTURE_FONT").unwrap_or_default();
    std::fs::create_dir_all(&folder).expect("folder");
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture");
    let cases = fixture["cases"].as_array().expect("cases");
    let rows_high = cases.len().div_ceil(COLUMNS);
    let world = (CELL.0 * COLUMNS as f64, CELL.1 * rows_high as f64);
    for locale in ["en", "de"] {
        for (theme_name, board) in [("light", &ui_styling::BOARD_LIGHT), ("dark", &ui_styling::BOARD_DARK)] {
            let mut nodes = Vec::new();
            let mut facts = Vec::new();
            let mut computing = None;
            for (index, case) in cases.iter().enumerate() {
                let parsed = parse(&case["node"].to_string(), JsonMemberPolicy::Reject).expect("node json");
                let mut node = DagNodeSpec::from_value(to_dsl_value(&parsed)).expect("node");
                node.id = format!("c{index}");
                (node.x, node.y) = ((index % COLUMNS) as f64 * CELL.0 + CELL.0 * 0.5, (index / COLUMNS) as f64 * CELL.1 + CELL.1 * 0.5);
                if case["status"] == "computing" {
                    computing = Some(node.id.clone());
                }
                facts.push((node.id.clone(), facts_of(&case["facts"][locale])));
                nodes.push(node);
            }
            let mut host = DagHost::from_host_snapshot_without_layout(DagHostSnapshot { schema: "dag.hostDocument".into(), camera: DagCamera { x: 0.0, y: 0.0, zoom: 1.0 }, nodes, edges: Vec::new() });
            host.viewport.canvas_theme = CanvasPalette::from_board_palette(board);
            host.graph.set_all_node_facts(facts);
            set_computing_progress(&mut host.graph, &mut host.paint, computing.as_deref(), &[]);
            let ground = host.viewport.canvas_theme.raster_clear.to_rgba8();
            for (level_name, zoom) in ZOOMS {
                let size = (world.0 * zoom, world.1 * zoom);
                host.viewport.set_viewport(size.0 as u32, size.1 as u32, 1.0);
                host.graph.set_camera(world.0 * 0.5, world.1 * 0.5, zoom);
                let mut out = format!("<svg xmlns='http://www.w3.org/2000/svg' width='{0}' height='{1}' viewBox='0 0 {0} {1}' font-family='CanvasLabel'>\n<style>@font-face{{font-family:CanvasLabel;src:url('file://{font}')}}</style>\n<rect width='100%' height='100%' fill='#{2:02x}{3:02x}{4:02x}'/>\n", size.0, size.1, ground.r, ground.g, ground.b);
                let mut scene = Scene::new();
                host.paint_scene(&mut scene, size.0 as u32, size.1 as u32, 1.0);
                draw_scene(&mut out, &scene);
                draw_rows(&mut out, &host, size);
                out.push_str("</svg>\n");
                std::fs::write(format!("{folder}/{locale}-{theme_name}-{level_name}.svg"), out).expect("sheet");
            }
        }
    }
}
