use super::*;
use flow_extension_sdk::{boolean_segments_json, dispose_drawing, export_pdf_json, export_svg_json, render_scene_json, retain_drawing_handles, with_drawing_kernel, DrawingHandle, DrawingKernel, DrawingStore, FillStyle, LineCap, LineJoin, StrokeStyle};
use neural_engine::EvalError;
use semio_framework_pack_json::{object, parse, JsonMemberPolicy, Value as Json};

const CASES: &str = include_str!("../🧫️fixtures/🔣️.json");
const TRANSLATIONS: &str = include_str!("../../🌐️translations/🔣️.json");

fn kernel_read_guard() -> std::sync::RwLockReadGuard<'static, ()> {
    KERNEL_TEST_LOCK.read().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn kernel_write_guard() -> std::sync::RwLockWriteGuard<'static, ()> {
    KERNEL_TEST_LOCK.write().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn json(text: &str) -> Json {
    parse(text, JsonMemberPolicy::Reject).expect("fixture JSON")
}

fn value_of(source: &Json) -> Value {
    if let Some(op) = source.get("$draw").and_then(Json::as_str) {
        return evaluate(op, source.get("input")).expect("nested drawing").get("draw.drawing").expect("drawing output").clone();
    }
    if let Some(items) = source.as_array() {
        return Value::Dictionary(items.iter().enumerate().fold(Dictionary::with_schema("list"), |list, (index, item)| list.insert(index.to_string(), value_of(item))));
    }
    if let Some(members) = source.as_object() {
        let schema = source.get("$schema").and_then(Json::as_str).unwrap_or("point");
        return Value::Dictionary(members.iter().filter(|(key, _)| *key != "$schema").fold(Dictionary::with_schema(schema), |dictionary, (key, member)| dictionary.insert(key, value_of(member))));
    }
    Value::Atom(match source {
        Json::Bool(value) => Atom::Boolean(*value),
        Json::String(value) => Atom::String(value.clone()),
        other => Atom::Decimal(other.as_f64().expect("number")),
    })
}

/// ▶️ Evaluates an operator the way the engine does: channel defaults first, then the connected values; `null` disconnects.
fn evaluate(op: &str, inputs: Option<&Json>) -> Result<Dictionary, EvalError> {
    let row = table().into_iter().find(|row| row.id == op).unwrap_or_else(|| panic!("unknown operator {op}"));
    let given = inputs.and_then(Json::as_object);
    let mut input = Dictionary::new();
    for channel in &row.inputs {
        if let Some(default) = channel.default.as_ref().filter(|_| given.and_then(|given| given.get(&channel.name)).is_none()) {
            input = input.insert(channel.name.clone(), default.clone());
        }
    }
    for (key, member) in given.into_iter().flat_map(|given| given.iter()) {
        if !member.is_null() {
            input = input.insert(key, value_of(member));
        }
    }
    let registry = neural_engine::ColdOwner::new(module_registry());
    registry.dispatch_cold(op, input).map(neural_engine::ColdOwner::into_inner)
}

fn number_of(value: f64) -> Json {
    Json::from(value)
}

fn numbers_of(values: &[f64]) -> Json {
    Json::Array(values.iter().copied().map(number_of).collect())
}

fn record<const N: usize>(members: [(&str, Json); N]) -> Json {
    object(members.map(|(key, value)| (key.to_string(), value)))
}

fn style_of(fill: Option<&FillStyle>, stroke: Option<&StrokeStyle>) -> (Json, Json) {
    let stops = |stops: &[flow_extension_sdk::GradientStop]| Json::Array(stops.iter().map(|stop| record([("offset", number_of(stop.offset)), ("color", numbers_of(&stop.color))])).collect());
    let fill = match fill {
        Some(FillStyle::Solid { color }) => record([("kind", Json::from("solid")), ("color", numbers_of(color))]),
        Some(FillStyle::LinearGradient { x2, stops: list, .. }) => record([("kind", Json::from("linearGradient")), ("x2", number_of(*x2)), ("stops", stops(list))]),
        Some(FillStyle::RadialGradient { r, stops: list, .. }) => record([("kind", Json::from("radialGradient")), ("r", number_of(*r)), ("stops", stops(list))]),
        None => Json::Null,
    };
    let stroke = match stroke {
        Some(stroke) => record([
            ("width", number_of(stroke.width)),
            ("color", numbers_of(&stroke.color)),
            ("cap", Json::from(match stroke.cap { LineCap::Butt => "butt", LineCap::Round => "round", LineCap::Square => "square" })),
            ("join", Json::from(match stroke.join { LineJoin::Miter => "miter", LineJoin::Round => "round", LineJoin::Bevel => "bevel" })),
            ("dash", numbers_of(&stroke.dash)),
        ]),
        None => Json::Null,
    };
    (fill, stroke)
}

/// 🧾️ Measurable facts of a drawing value, compared with the shared cases.
fn summary(drawing: &Dictionary) -> Json {
    let text = |key: &str| drawing.get(key).and_then(Value::as_atom).and_then(Atom::as_str).unwrap_or_default().to_string();
    let handle = DrawingHandle(text("handle"));
    let scene = with_drawing_kernel(|store| store.flatten_scene(&handle).map_err(values::kernel)).expect("flatten");
    let leaves = geometry::leaves(&scene);
    let flats: Vec<(Vec<geometry::Flat>, bool)> = leaves.iter().map(|leaf| (values::flat(&leaf.segments).expect("flat"), leaf.text)).collect();
    let outlines = || flats.iter().filter(|(_, text)| !text).map(|(flats, _)| flats);
    let box_of = |flats: &[geometry::Flat]| numbers_of(&geometry::bounds(flats).unwrap_or_default());
    let all: Vec<geometry::Flat> = flats.iter().flat_map(|(flats, _)| flats.clone()).collect();
    let start = outlines().flat_map(|flats| flats.first()).filter_map(|flat| flat.points.first()).next().copied().unwrap_or_default();
    let (fill, stroke) = style_of(scene.nodes.first().and_then(|node| node.fill.as_ref()), scene.nodes.first().and_then(|node| node.stroke.as_ref()));
    let clipped = scene.nodes.first().and_then(|node| node.clip.as_ref()).map_or(Json::Null, |clip| box_of(&values::flat(clip).expect("flat clip")));
    record([
        ("kind", Json::from(text("kind"))),
        ("name", Json::from(text("name"))),
        ("shapes", number_of(leaves.len() as f64)),
        ("contours", number_of(outlines().map(Vec::len).sum::<usize>() as f64)),
        ("area", number_of(outlines().map(|flats| geometry::area(flats)).sum())),
        ("length", number_of(outlines().map(|flats| geometry::length(flats)).sum())),
        ("bounds", box_of(&all)),
        ("boxes", Json::Array(flats.iter().map(|(flats, _)| box_of(flats)).collect())),
        ("start", numbers_of(&start)),
        ("opacity", number_of(scene.nodes.first().map_or(1.0, |node| node.opacity))),
        ("fill", fill),
        ("stroke", stroke),
        ("clipped", clipped),
    ])
}

fn plain(value: &Value) -> Json {
    let Some(dictionary) = value.as_dictionary() else {
        let atom = value.as_atom().expect("atom");
        return atom.as_bool().map(Json::from).or_else(|| atom.as_str().map(Json::from)).or_else(|| atom.as_f64().map(number_of)).expect("plain atom");
    };
    match dictionary.schema() {
        Some("draw.drawing") => summary(dictionary),
        Some("list") => Json::Array(flow_extension_sdk::authoring::read_items(&Dictionary::new().insert("list", value.clone()), "list").expect("list").into_iter().map(plain).collect()),
        Some("point" | "vector") => record([("x", plain(dictionary.get("x").expect("x"))), ("y", plain(dictionary.get("y").expect("y")))]),
        _ => plain(dictionary.get("value").expect("value")),
    }
}

fn matches(expected: &Json, actual: &Json, at: &str) -> Result<(), String> {
    let differ = || Err(format!("{at}: expected {} got {}", semio_framework_pack_json::to_string(expected), semio_framework_pack_json::to_string(actual)));
    if let Some(needle) = expected.get("contains").and_then(Json::as_str) {
        return if actual.as_str().is_some_and(|text| text.contains(needle)) { Ok(()) } else { differ() };
    }
    if let Some(prefix) = expected.get("startsWith").and_then(Json::as_str) {
        return if actual.as_str().is_some_and(|text| text.starts_with(prefix)) { Ok(()) } else { differ() };
    }
    if let Some(members) = expected.as_object() {
        return members.iter().try_for_each(|(key, member)| matches(member, actual.get(key).unwrap_or(&Json::Null), &format!("{at}.{key}")));
    }
    if let Some(items) = expected.as_array() {
        return match actual.as_array() {
            Some(others) if others.len() == items.len() => items.iter().zip(others).enumerate().try_for_each(|(index, (item, other))| matches(item, other, &format!("{at}[{index}]"))),
            _ => differ(),
        };
    }
    match (expected.as_f64(), actual.as_f64()) {
        (Some(expected), Some(actual)) if (expected - actual).abs() <= 1e-3 + 5e-4 * expected.abs() => Ok(()),
        (Some(_), _) => differ(),
        _ if expected == actual => Ok(()),
        _ => differ(),
    }
}

#[test]
fn shared_cases_hold() {
    let _guard = kernel_read_guard();
    let cases = json(CASES);
    let mut failures = Vec::new();
    for (index, case) in cases.as_array().expect("cases").iter().enumerate() {
        let op = case.get("op").and_then(Json::as_str).expect("op");
        let label = format!("#{index} {op}");
        match (evaluate(op, case.get("input")), case.get("refuses").and_then(Json::as_str)) {
            (Err(error), Some(needle)) if error.to_string().contains(needle) => {}
            (Err(error), Some(needle)) => failures.push(format!("{label}: refusal `{error}` lacks `{needle}`")),
            (Ok(_), Some(needle)) => failures.push(format!("{label}: should refuse with `{needle}`")),
            (Err(error), None) => failures.push(format!("{label}: {error}")),
            (Ok(output), None) => {
                for (channel, expected) in case.get("expect").and_then(Json::as_object).expect("expect").iter() {
                    let actual = output.get(channel).map_or(Json::Null, plain);
                    if let Err(failure) = matches(expected, &actual, channel) {
                        failures.push(format!("{label}: {failure}"));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} failing cases:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn every_operator_is_described_translated_and_covered() {
    let cases = json(CASES);
    let cases = cases.as_array().expect("cases");
    let translations = json(TRANSLATIONS);
    let rows = table();
    let unique = |values: Vec<&str>, what: &str| {
        let mut sorted = values.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), values.len(), "{what} is not unique: {values:?}");
    };
    unique(rows.iter().map(|row| row.id).collect(), "id");
    unique(rows.iter().map(|row| row.icon).collect(), "icon");
    assert_eq!(translations.as_object().expect("translations").iter().count(), rows.len());
    for row in &rows {
        let id = row.id;
        assert!(id.starts_with("draw.") && row.icon.starts_with("emoji:") && !row.group.is_empty(), "{id}");
        assert!(!row.summary.is_empty() && row.summary.chars().count() <= 80, "{id} summary");
        for refusing in [false, true] {
            assert!(cases.iter().any(|case| case.get("op").and_then(Json::as_str) == Some(id) && case.get("refuses").is_some() == refusing), "{id} lacks a case (refusal: {refusing})");
        }
        assert!(cases.iter().filter(|case| case.get("op").and_then(Json::as_str) == Some(id)).count() >= 3, "{id} needs a normal, an edge and a refusing case");
        for channels in [&row.inputs, &row.outputs] {
            unique(channels.iter().map(|channel| channel.code.as_str()).collect(), id);
            unique(channels.iter().map(|channel| channel.abbreviation.as_str()).collect(), id);
            unique(channels.iter().map(|channel| channel.name.as_str()).collect(), id);
            unique(channels.iter().map(|channel| channel.full_name.as_str()).collect(), id);
        }
        assert!(row.outputs.iter().all(|output| row.inputs.iter().all(|input| input.name != output.name)), "{id} reuses an input name as output");
        let entry = translations.get(id).unwrap_or_else(|| panic!("{id} is not translated"));
        let texts = |node: &Json, what: &str| {
            for language in ["en", "de"] {
                assert!(node.get(language).and_then(Json::as_str).is_some_and(|text| !text.is_empty() && text != id), "{id} {what} {language}");
            }
        };
        texts(entry.get("name").expect("name"), "name");
        texts(entry.get("summary").expect("summary"), "summary");
        assert_eq!(entry.get("name").and_then(|name| name.get("en")).and_then(Json::as_str), Some(row.name));
        texts(entry.get("group").expect("group"), "group");
        for control in controls().iter().filter(|control| control.operator == id) {
            assert!(row.inputs.iter().any(|input| input.name == control.channel), "{id}.{} has a control but no input", control.channel);
            for choice in &control.choices {
                texts(entry.get("choices").and_then(|choices| choices.get(choice)).unwrap_or_else(|| panic!("{id} choice {choice} is not translated")), choice);
            }
        }
        for channel in row.inputs.iter().chain(&row.outputs) {
            assert!(!channel.value_types.is_empty(), "{id}.{} has no value type", channel.name);
            assert!(channel.value_types != ["list"] || !channel.item_types.is_empty(), "{id}.{} has no item type", channel.name);
            texts(entry.get("channels").and_then(|channels| channels.get(&channel.name)).unwrap_or_else(|| panic!("{id}.{} is not translated", channel.name)), &channel.name);
        }
    }
}

#[test]
fn repeated_evaluation_does_not_accumulate_drawings() {
    let _guard = kernel_write_guard();
    retain_drawing_handles(&[]);
    let graph = json(r#"{"drawing":{"$draw":"draw.style.fill","input":{"drawing":{"$draw":"draw.shape.dimension","input":{}}}},"count":5}"#);
    let held = || with_drawing_kernel(|store| Ok(store.registry_len())).expect("kernel");
    evaluate("draw.array.linear", Some(&graph)).expect("first evaluation");
    let first = held();
    for _ in 0..25 {
        evaluate("draw.array.linear", Some(&graph)).expect("repeated evaluation");
    }
    assert_eq!(held(), first, "equal inputs must reuse the stored drawings");
    retain_drawing_handles(&[]);
    assert_eq!(held(), 0, "purging releases every drawing");
}

#[test]
fn a_retained_group_keeps_its_children() {
    let _guard = kernel_write_guard();
    let merged = evaluate("draw.group.merge", Some(&json(r#"{"a":{"$draw":"draw.shape.rect"},"b":{"$draw":"draw.shape.circle"}}"#))).expect("merge");
    let drawing = merged.get("draw.drawing").and_then(Value::as_dictionary).expect("drawing");
    let handle = drawing.get("handle").and_then(Value::as_atom).and_then(Atom::as_str).expect("handle").to_string();
    retain_drawing_handles(&[handle]);
    assert_eq!(summary(drawing).get("shapes").and_then(Json::as_f64), Some(2.0));
}

#[test]
fn disposing_a_drawing_removes_its_handle() {
    let _guard = kernel_write_guard();
    let output = evaluate("draw.shape.rect", None).expect("rect");
    let handle = output.get("draw.drawing").and_then(Value::as_dictionary).and_then(|drawing| drawing.get("handle")).and_then(Value::as_atom).and_then(Atom::as_str).expect("handle").to_string();
    assert_eq!(handle.len(), 64);
    assert!(json(&render_scene_json(&handle)).get("nodes").is_some());
    assert!(json(&export_svg_json(&handle)).get("svg").is_some());
    assert!(json(&export_pdf_json(&handle)).get("pdf").is_some());
    dispose_drawing(&handle);
    assert!(json(&render_scene_json(&handle)).get("error").is_some());
}

#[test]
fn manifest_lists_every_draw_operator() {
    let manifest = extension_manifest_json();
    for row in table() {
        assert!(manifest.contains(row.id), "{} is missing", row.id);
    }
}

#[semio_framework_async_macros::async_test]
async fn render_scene_json_returns_error_for_unknown_handle() {
    let json = semio_framework_pack_json::parse(&render_scene_json("drawing-missing-999"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(json.get("error").is_some());
}

#[semio_framework_async_macros::async_test]
async fn export_svg_json_returns_error_for_unknown_handle() {
    let json = semio_framework_pack_json::parse(&export_svg_json("drawing-missing-999"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(json.get("error").is_some());
}

#[semio_framework_async_macros::async_test]
async fn export_pdf_json_returns_error_for_unknown_handle() {
    let json = semio_framework_pack_json::parse(&export_pdf_json("drawing-missing-999"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(json.get("error").is_some());
}

#[semio_framework_async_macros::async_test]
async fn boolean_segments_json_unions_identical_neutral_trace_paths() {
    let law=semio_framework_pack_json::parse(include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🎞️actions-b/📤️drawing-export-and-snapshots/🔍️trace/📐️.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let row=law.get("cases").and_then(|v|v.as_array()).unwrap().iter().find(|v|v.get("name").and_then(|v|v.as_str())==Some("former extension trace square")).unwrap();
    let segments_json=semio_framework_pack_json::to_string(row.get("expected").unwrap());
    let result = semio_framework_pack_json::parse(&boolean_segments_json(&segments_json, &segments_json, "union"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(result.get("segments").is_some());
}

#[semio_framework_async_macros::async_test]
async fn boolean_segments_json_reports_malformed_json_input() {
    let result = semio_framework_pack_json::parse(&boolean_segments_json("not json", "{}", "union"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(result.get("error").is_some());
}

#[semio_framework_async_macros::async_test]
async fn boolean_segments_json_propagates_upstream_error() {
    let upstream_error = semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("error".to_string(), semio_framework_pack_json::Value::from("upstream boom"))]));
    let result = semio_framework_pack_json::parse(&boolean_segments_json(&upstream_error, "{\"segments\":[]}", "union"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(result.get("error").and_then(|v| v.as_str()), Some("upstream boom"));
}

#[semio_framework_async_macros::async_test]
async fn boolean_segments_json_reports_missing_segments_field() {
    let result = semio_framework_pack_json::parse(&boolean_segments_json("{}", "{\"segments\":[]}", "union"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(result.get("error").and_then(|v| v.as_str()), Some("missing segments"));
}

#[semio_framework_async_macros::async_test]
async fn bundle_contributes_the_draw_manifest_once() {
    use semio_plugin::{extension_activate, extension_manifest, install_extension_bundle, ExtensionBundle};

    let mut original_caller = semio_plugin::app::OriginalFixtureCaller::admit().expect("original extension fixture caller");
    let mut cx = original_caller.context();
    let topic = flow_extension_sdk::flow_extension_topic(&extension_manifest_json());
    let bundle = ExtensionBundle::new("flow-extension-draw", semio_plugin::LocalizedLabel::native("Draw", "Zeichnen"), "0.1.0")
        .extends("flow")
        .contributes_topic(topic.topic, topic.payload)
        .resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry())).owned_handler("evaluate");
    assert!(install_extension_bundle(&mut Some(bundle)).await.unwrap());
    let installed = extension_manifest().await;
    assert_eq!(installed.topic_contributions.len(), 1);
    assert_eq!(installed.topic_contributions[0].topic, "flow.extension");
    extension_activate().await.expect("activate");
    semio_plugin::plugin_runtime::extension_dispose_cold(&mut cx).unwrap();
    let fuel = cx.fuel_remaining();
    drop(cx);
    original_caller.retire(fuel).expect("original extension fixture source close");
}

#[test]
fn drawing_response_carries_the_authoritative_portable_stroked_rectangle(){
 use neural_engine::ColdRetire;
 let fixture=semio_framework_pack_json::parse(include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔐️scene-read/🔣️wire/🧪️tests/🔣️.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
 let mut store=DrawingStore::new();let rect=store.rect(0.0,0.0,30.0,10.0).unwrap();
 let styled=store.set_stroke(&rect,StrokeStyle{color:[0.0,0.0,0.0,1.0],width:1.0,cap:LineCap::Butt,join:LineJoin::Miter,dash:Vec::new()}).unwrap();
 let output=values::drawing_dict(&store,&styled,None).unwrap();
 drop(store); let other=DrawingStore::new(); assert!(other.entry(&styled).is_err(),"remote component has no sender-local store entry");
 let wire=output.get("projection").and_then(Value::as_atom).and_then(Atom::as_str).unwrap();
 let view=flow_extension_sdk::decode_rectangle_projection(wire).expect("portable rectangle");
 assert_eq!([view.x,view.y,view.width,view.height],[0.0,0.0,30.0,10.0]);assert_eq!(view.stroke.unwrap().color,[0.0,0.0,0.0,1.0]);
 assert_eq!(wire,fixture.get("cases").and_then(|v|v.as_array()).and_then(|rows|rows.first()).and_then(|v|v.get("wire")).and_then(|v|v.as_str()).unwrap());
 output.retire_cold();
}
