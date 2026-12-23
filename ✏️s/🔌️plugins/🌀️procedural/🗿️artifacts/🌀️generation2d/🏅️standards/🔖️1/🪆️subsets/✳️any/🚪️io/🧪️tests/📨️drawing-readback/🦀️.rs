//! 📨️ Law: the drawing of every draw operator, held by the store of one process, reaches the preview and every offered
//! export of a second process whose own store never held it. The owner process is this test binary run again; the pages
//! `readScene` carries are all that passes between the two. resvg reads what both sides paint.
//!
//! @see https://www.w3.org/TR/SVG11/

use neural_engine::{Atom, ColdOwner, Dictionary, Value};
use resvg::{tiny_skia, usvg};
use semio_framework_pack_json::{object, parse, to_string, JsonMemberPolicy, Value as Json};
use semio_os_flow::{accept_drawing_scene_page, drawing_scene_json, drawing_scene_page, render_scene_json, DrawingScenePage};
use semio_s_artifact_procedural_2d_io::export::formats::{ExportSource, EXPORT_FORMATS};
use std::collections::BTreeMap;
use std::fmt::Write;

const CASES: &str = include_str!("../../../../../../../../../../🌊️flow/🧩️extensions/🖍️draw/🧪️tests/🧫️fixtures/🔣️.json");
const OWNER: &str = "SEMIO_DRAWING_OWNER_FILE";
const LAW: &str = "every_operator_drawing_reaches_the_reader_of_another_process";

fn json(text: &str) -> Json {
    parse(text, JsonMemberPolicy::Reject).expect("JSON")
}

fn record<const N: usize>(members: [(&str, Json); N]) -> Json {
    object(members.map(|(key, value)| (key.to_string(), value)))
}

fn list(value: &Json) -> &[Json] {
    value.as_array().map(|items| &items[..]).unwrap_or_default()
}

fn text<'a>(value: &'a Json, key: &str) -> &'a str {
    value.get(key).and_then(Json::as_str).unwrap_or_else(|| panic!("{key} is missing"))
}

fn count(value: &Json, key: &str) -> usize {
    value.get(key).and_then(Json::as_f64).unwrap_or_else(|| panic!("{key} is missing")) as usize
}

fn value_of(registry: &neural_engine::Registry, source: &Json) -> Value {
    if let Some(op) = source.get("$draw").and_then(Json::as_str) {
        return evaluate(registry, op, source.get("input")).expect("nested drawing").get("draw.drawing").expect("drawing output").clone();
    }
    if let Some(items) = source.as_array() {
        return Value::Dictionary(items.iter().enumerate().fold(Dictionary::with_schema("list"), |list, (index, item)| list.insert(index.to_string(), value_of(registry, item))));
    }
    if let Some(members) = source.as_object() {
        let schema = source.get("$schema").and_then(Json::as_str).unwrap_or("point");
        return Value::Dictionary(members.iter().filter(|(key, _)| *key != "$schema").fold(Dictionary::with_schema(schema), |dictionary, (key, member)| dictionary.insert(key, value_of(registry, member))));
    }
    Value::Atom(match source {
        Json::Bool(value) => Atom::Boolean(*value),
        Json::String(value) => Atom::String(value.clone()),
        other => Atom::Decimal(other.as_f64().expect("number")),
    })
}

/// ▶️ Evaluates an operator the way the engine does: channel defaults first, then the connected values.
fn evaluate(registry: &neural_engine::Registry, op: &str, inputs: Option<&Json>) -> Option<Dictionary> {
    let given = inputs.and_then(Json::as_object);
    let mut input = Dictionary::new();
    for channel in &registry.operator_info(op)?.inputs {
        if let Some(default) = channel.default.as_ref().filter(|_| given.and_then(|given| given.get(&channel.name)).is_none()) {
            input = input.insert(channel.name.clone(), default.clone());
        }
    }
    for (key, member) in given.into_iter().flat_map(|given| given.iter()) {
        if !member.is_null() {
            input = input.insert(key, value_of(registry, member));
        }
    }
    registry.dispatch_cold(op, input).ok().map(ColdOwner::into_inner)
}

fn handles_of(value: &Value, handles: &mut Vec<String>) {
    let Some(dictionary) = value.as_dictionary() else { return };
    match dictionary.schema() {
        Some("draw.drawing") => handles.extend(dictionary.get("handle").and_then(Value::as_atom).and_then(|atom| atom.as_str()).map(str::to_string)),
        Some("list") => semio_os_flow::authoring::read_items(&Dictionary::new().insert("list", value.clone()), "list").expect("list").into_iter().for_each(|item| handles_of(item, handles)),
        _ => {}
    }
}

/// 🏠️ The owner: one drawing per draw operator, the first of the shared cases that paints something, as the pages a
/// reader is answered with.
fn own(file: &str) {
    let registry = ColdOwner::new(semio_s_plugin_flow_draw::module_registry());
    let cases = json(CASES);
    let mut drawings: BTreeMap<String, (usize, Json)> = BTreeMap::new();
    for case in list(&cases) {
        let op = text(case, "op");
        if case.get("refuses").is_some() || drawings.get(op).is_some_and(|(painted, _)| *painted > 0) {
            continue;
        }
        let Some(outputs) = evaluate(&registry, op, case.get("input")) else { continue };
        let mut handles = Vec::new();
        for (name, _) in case.get("expect").and_then(Json::as_object).into_iter().flat_map(|expect| expect.iter()) {
            if let Some(value) = outputs.get(name) {
                handles_of(value, &mut handles);
            }
        }
        let Some(handle) = handles.into_iter().next() else { continue };
        let nodes = json(&render_scene_json(&handle)).get("nodes").cloned().expect("owner scene");
        let mut pages = Vec::new();
        let mut from = 0;
        loop {
            let page = drawing_scene_page(&handle, from).expect("the owner holds its drawing");
            from += page.page.len();
            pages.push(record([("from", Json::from(page.from as f64)), ("total", Json::from(page.total as f64)), ("omitted", Json::from(page.omitted as f64)), ("page", Json::from(page.page))]));
            if from >= page.total {
                break;
            }
        }
        let painted = list(&nodes).len();
        drawings.insert(op.to_string(), (painted, record([("op", Json::from(op)), ("handle", Json::from(handle)), ("nodes", nodes), ("pages", Json::Array(pages))])));
    }
    let missing: Vec<&str> = registry.operator_infos().filter(|info| info.outputs.iter().any(|output| output.name.starts_with("draw.drawing")) && !drawings.contains_key(&info.id)).map(|info| info.id.as_str()).collect();
    assert!(missing.is_empty(), "draw operators without a drawing among the shared cases: {missing:?}");
    std::fs::write(file, to_string(&Json::Array(drawings.into_values().map(|(_, drawing)| drawing).collect()))).expect("the pages are written");
}

fn path_data(segments: Option<&Json>) -> String {
    let mut data = String::new();
    let at = |segment: &Json, key: &str| segment.get(key).map(list).map(|point| format!("{} {}", point[0].as_f64().expect("x"), point[1].as_f64().expect("y"))).expect("point");
    let number = |segment: &Json, key: &str| segment.get(key).and_then(Json::as_f64).expect("number");
    let flag = |segment: &Json, key: &str| u8::from(segment.get(key).and_then(Json::as_bool).expect("flag"));
    for segment in segments.map(list).unwrap_or_default() {
        let _ = match text(segment, "kind") {
            "move" => write!(data, "M {} ", at(segment, "to")),
            "line" => write!(data, "L {} ", at(segment, "to")),
            "quad" => write!(data, "Q {} {} ", at(segment, "ctrl"), at(segment, "to")),
            "cubic" => write!(data, "C {} {} {} ", at(segment, "ctrl1"), at(segment, "ctrl2"), at(segment, "to")),
            "arc" => write!(data, "A {} {} {} {} {} {} ", number(segment, "rx"), number(segment, "ry"), number(segment, "rotation"), flag(segment, "largeArc"), flag(segment, "sweep"), at(segment, "to")),
            "close" => write!(data, "Z "),
            other => panic!("unknown preview segment {other}"),
        };
    }
    data
}

fn color(value: Option<&Json>) -> (String, f64) {
    let channels: Vec<f64> = value.map(list).unwrap_or_default().iter().map(|channel| channel.as_f64().expect("channel")).collect();
    let byte = |channel: f64| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    (format!("#{:02x}{:02x}{:02x}", byte(channels[0]), byte(channels[1]), byte(channels[2])), channels[3])
}

/// 🖌️ The preview's canvas layers painted as SVG by their canvas meaning; text is compared by content instead.
fn painted_layers(layers: &[Json]) -> String {
    let mut body = String::new();
    for (index, layer) in layers.iter().enumerate() {
        if layer.get("text").is_some() {
            continue;
        }
        let number = |value: Option<&Json>, fallback: f64| value.and_then(Json::as_f64).unwrap_or(fallback);
        let opacity = number(layer.get("opacity"), 1.0);
        let matrix = layer.get("transform").map(list).unwrap_or_default().iter().map(|entry| entry.as_f64().expect("matrix").to_string()).collect::<Vec<_>>().join(",");
        let mut attributes = format!(r#" d="{}" transform="matrix({matrix})" fill-rule="{}""#, path_data(layer.get("segments")), text(layer, "fillRule"));
        match layer.get("fill").filter(|fill| !fill.is_null()) {
            None => attributes.push_str(r#" fill="none""#),
            Some(fill) if text(fill, "kind") == "solid" => {
                let (hex, alpha) = color(fill.get("color"));
                let _ = write!(attributes, r#" fill="{hex}" fill-opacity="{}""#, alpha * opacity);
            }
            Some(fill) => {
                let tag = text(fill, "kind");
                let keys: &[&str] = if tag == "linearGradient" { &["x1", "y1", "x2", "y2"] } else { &["cx", "cy", "r"] };
                let _ = write!(body, r#"<defs><{tag} id="preview-paint-{index}" gradientUnits="userSpaceOnUse""#);
                for key in keys {
                    let _ = write!(body, r#" {key}="{}""#, number(fill.get(key), 0.0));
                }
                body.push('>');
                for stop in fill.get("stops").map(list).unwrap_or_default() {
                    let (hex, alpha) = color(stop.get("color"));
                    let _ = write!(body, r#"<stop offset="{}" stop-color="{hex}" stop-opacity="{alpha}"/>"#, number(stop.get("offset"), 0.0));
                }
                let _ = write!(body, "</{tag}></defs>");
                let _ = write!(attributes, r#" fill="url(#preview-paint-{index})" fill-opacity="{opacity}""#);
            }
        }
        if let Some(stroke) = layer.get("stroke").filter(|stroke| !stroke.is_null()) {
            let (hex, alpha) = color(stroke.get("color"));
            let _ = write!(attributes, r#" stroke="{hex}" stroke-opacity="{}" stroke-width="{}" stroke-linecap="{}" stroke-linejoin="{}" stroke-miterlimit="{}""#, alpha * opacity, number(stroke.get("width"), 1.0), text(stroke, "cap"), text(stroke, "join"), number(stroke.get("miterLimit"), 4.0));
            let dash: Vec<String> = stroke.get("dash").map(list).unwrap_or_default().iter().filter_map(Json::as_f64).map(|length| length.to_string()).collect();
            if !dash.is_empty() {
                let _ = write!(attributes, r#" stroke-dasharray="{}""#, dash.join(","));
            }
        }
        match layer.get("clipPaths").and_then(|clips| list(clips).first()) {
            Some(clip) => {
                let _ = write!(body, r#"<defs><clipPath id="preview-clip-{index}" clipPathUnits="userSpaceOnUse"><path d="{}"/></clipPath></defs><g clip-path="url(#preview-clip-{index})"><path{attributes}/></g>"#, path_data(clip.get("segments")));
            }
            None => {
                let _ = write!(body, "<path{attributes}/>");
            }
        }
    }
    body
}

/// 👁️ resvg's pixels of one SVG document, at most 1024 on the long side.
fn raster(svg: &str) -> tiny_skia::Pixmap {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).unwrap_or_else(|error| panic!("resvg refuses the document: {error}: {svg}"));
    let size = tree.size();
    let scale = (1024.0 / size.width().max(size.height())).min(1.0);
    let mut pixmap = tiny_skia::Pixmap::new((size.width() * scale).ceil() as u32, (size.height() * scale).ceil() as u32).expect("pixmap");
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap
}

/// 🧲️ How many clearly painted pixels of `from` have no painted pixel of `to` within one step.
fn strays(from: &tiny_skia::Pixmap, to: &tiny_skia::Pixmap) -> usize {
    let (width, height) = (from.width() as i64, from.height() as i64);
    let alpha = |pixmap: &tiny_skia::Pixmap, x: i64, y: i64| pixmap.data()[((y * width + x) * 4 + 3) as usize];
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .filter(|&(x, y)| alpha(from, x, y) > 160 && !(-1..=1).any(|dy| (-1..=1).any(|dx| (0..width).contains(&(x + dx)) && (0..height).contains(&(y + dy)) && alpha(to, x + dx, y + dy) > 32)))
        .count()
}

/// 🖥️ The reader: it holds no drawing, keeps the answered pages and paints preview and exports from them.
fn read(drawings: &Json) {
    let mut compared = 0;
    for drawing in list(drawings) {
        let (op, handle) = (text(drawing, "op"), text(drawing, "handle"));
        assert!(json(&render_scene_json(handle)).get("error").is_some(), "{op}: the reader's own store must not hold the drawing");
        for page in drawing.get("pages").map(list).unwrap_or_default() {
            accept_drawing_scene_page(&DrawingScenePage { handle: handle.to_string(), from: count(page, "from"), total: count(page, "total"), omitted: count(page, "omitted"), page: text(page, "page").to_string() });
        }
        let scene = drawing_scene_json(handle).unwrap_or_else(|| panic!("{op}: incomplete read"));
        assert_eq!(json(&scene).get("nodes"), drawing.get("nodes"), "{op}");
        let layers = semio_os_flow_preview::scene_layers_from_drawing_handle(handle, "law");
        assert!(layers.iter().all(|layer| !text(layer, "id").ends_with("-note")), "{op}: a whole drawing needs no note");
        let mut files = BTreeMap::new();
        for format in EXPORT_FORMATS.iter().filter(|format| matches!(format.source, ExportSource::Drawing(_))) {
            match format.write_scenes(std::slice::from_ref(&scene)) {
                Ok(file) => {
                    files.insert(format.id, file);
                }
                Err(error) => assert!(layers.is_empty(), "{op}: {} refuses a drawing the preview paints: {error}", format.id),
            }
        }
        let Some(svg) = files.get("svg").map(|file| file.value.data.as_str()) else { continue };
        let head = &svg[..svg.find("<g ").and_then(|group| svg[group..].find('>').map(|end| group + end + 1)).expect("page group")];
        let exported = raster(svg);
        let previewed = raster(&format!("{head}{}</g></svg>", painted_layers(&layers)));
        let has_text = layers.iter().any(|layer| layer.get("text").is_some());
        let document = usvg::roxmltree::Document::parse(svg).expect("an independent XML reader accepts the SVG");
        let written: String = document.descendants().filter_map(|node| node.is_text().then(|| node.text()).flatten()).collect::<Vec<_>>().join("\n");
        for content in layers.iter().filter_map(|layer| layer.get("text").and_then(|body| body.get("content")).and_then(Json::as_str)) {
            assert!(content.lines().all(|line| written.contains(line)), "{op}: the SVG lacks the previewed text {content:?}");
        }
        if !has_text {
            assert_eq!((exported.width(), exported.height()), (previewed.width(), previewed.height()), "{op}");
            let painted = exported.data().chunks(4).filter(|pixel| pixel[3] > 0).count();
            let differing = exported.data().chunks(4).zip(previewed.data().chunks(4)).filter(|(left, right)| left.iter().zip(right.iter()).any(|(a, b)| a.abs_diff(*b) > 48)).count();
            assert!(differing <= painted / 100 + 4, "{op}: preview and SVG differ in {differing} of {painted} painted pixels");
            compared += 1;
        }
        if let Some(png) = files.get("png") {
            let pixmap = tiny_skia::Pixmap::decode_png(&semio_framework_io_base64::base64_standard_decode(&png.value.data).expect("base64")).unwrap_or_else(|error| panic!("{op}: {error}"));
            if !has_text && png.notices.is_empty() && (pixmap.width(), pixmap.height()) == (exported.width(), exported.height()) {
                assert_eq!((strays(&pixmap, &exported), strays(&exported, &pixmap)), (0, 0), "{op}: PNG and SVG cover different pixels");
            }
        }
        if let Some(pdf) = files.get("pdf") {
            assert!(semio_framework_io_base64::base64_standard_decode(&pdf.value.data).expect("base64").starts_with(b"%PDF-1.4"), "{op}");
        }
        if let Some(dxf) = files.get("dxf") {
            assert!(dxf.value.data.contains("ENTITIES"), "{op}");
        }
    }
    assert!(compared >= 30, "only {compared} drawings were compared pixel by pixel");
}

#[test]
fn every_operator_drawing_reaches_the_reader_of_another_process() {
    if let Ok(file) = std::env::var(OWNER) {
        return own(&file);
    }
    let file = std::env::temp_dir().join(format!("semio-drawing-readback-{}.json", std::process::id()));
    let status = std::process::Command::new(std::env::current_exe().expect("test binary")).args(["--exact", LAW]).env(OWNER, &file).status().expect("owner process");
    assert!(status.success(), "the owner process failed");
    let drawings = json(&std::fs::read_to_string(&file).expect("pages"));
    std::fs::remove_file(&file).expect("the pages are removed");
    assert!(list(&drawings).len() >= 50, "{} drawings", list(&drawings).len());
    read(&drawings);
}
