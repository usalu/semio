use super::*;
use flow_extension_sdk::{boolean_segments_json, dispose_drawing, export_pdf_json, export_svg_json, render_scene_json, retain_drawing_handles, with_drawing_kernel, DrawingHandle, DrawingKernel, DrawingStore, FillRule, FillStyle, LineCap, LineJoin, StrokeStyle};
use neural_engine::{output_notices, ColdOwner, ColdRetire, EvalError, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorPlanCursor, OperatorPlanStep};
use semio_framework_job::{close_original_source_effect_step, Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_pack_json::{object, parse, JsonMemberPolicy, Value as Json};
use semio_framework_value::{RetainedCloneGrant as Grant, RetirementDemand};

const CASES: &str = include_str!("../🧫️fixtures/🔣️.json");
const DIRECT: &str = include_str!("../🧫️fixtures/☝️direct/🔣️.json");
const TRANSLATIONS: &str = include_str!("../../🌐️translations/🔣️.json");

impl ColdRetire for Row {
    fn retire_cold(self) {
        self.inputs.retire_cold();
        self.outputs.retire_cold();
    }
}

fn rows() -> ColdOwner<Vec<Row>> {
    ColdOwner::new(table())
}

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
fn evaluate(op: &str, inputs: Option<&Json>) -> Result<ColdOwner<Dictionary>, EvalError> {
    let registry = neural_engine::ColdOwner::new(module_registry());
    registry.dispatch_cold(op, inputs_of(op, inputs))
}

fn inputs_of(op: &str, inputs: Option<&Json>) -> Dictionary {
    let rows = rows();
    let row = rows.iter().find(|row| row.id == op).unwrap_or_else(|| panic!("unknown operator {op}"));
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
    input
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
    let rule = scene.nodes.first().and_then(|node| node.fill_rule).map_or(Json::Null, |rule| Json::from(match rule { FillRule::Nonzero => "nonzero", FillRule::Evenodd => "evenodd" }));
    let miter = scene.nodes.first().and_then(|node| node.miter_limit).map_or(Json::Null, number_of);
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
        ("fillRule", rule),
        ("miterLimit", miter),
    ])
}

fn plain(value: &Value) -> Json {
    let Some(dictionary) = value.as_dictionary() else {
        let atom = value.as_atom().expect("atom");
        return atom.as_bool().map(Json::from).or_else(|| atom.as_str().map(Json::from)).or_else(|| atom.as_f64().map(number_of)).expect("plain atom");
    };
    match dictionary.schema() {
        Some("draw.drawing") => summary(dictionary),
        Some("list") => Json::Array(flow_extension_sdk::authoring::read_items(&ColdOwner::new(Dictionary::new().insert("list", value.clone())), "list").expect("list").into_iter().map(plain).collect()),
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
            (Err(error), Some(needle)) if error.to_string().contains(needle) && case.get("refusesDe").and_then(Json::as_str).is_none_or(|german| error.to_string().contains(german)) => {}
            (Err(error), Some(needle)) => failures.push(format!("{label}: refusal `{error}` lacks `{needle}`")),
            (Ok(_), Some(needle)) => failures.push(format!("{label}: should refuse with `{needle}`")),
            (Err(error), None) => failures.push(format!("{label}: {error}")),
            (Ok(output), None) => {
                for (channel, expected) in case.get("expect").and_then(Json::as_object).expect("expect").iter() {
                    let actual = if channel == "notices" {
                        Json::Array(output_notices(&output).into_iter().map(|found| Json::from(found.notice.code.as_str())).collect())
                    } else {
                        output.get(channel).map_or(Json::Null, plain)
                    };
                    if let Err(failure) = matches(expected, &actual, channel) {
                        failures.push(format!("{label}: {failure}"));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} failing cases:\n{}", failures.len(), failures.join("\n"));
}

fn handles_of(value: &Value, handles: &mut Vec<String>) {
    let Some(dictionary) = value.as_dictionary() else { return };
    match dictionary.schema() {
        Some("draw.drawing") => handles.extend(dictionary.get("handle").and_then(Value::as_atom).and_then(|atom| atom.as_str()).map(str::to_string)),
        Some("list") => flow_extension_sdk::authoring::read_items(&ColdOwner::new(Dictionary::new().insert("list", value.clone())), "list").expect("list").into_iter().for_each(|item| handles_of(item, handles)),
        _ => {}
    }
}

#[test]
fn every_drawing_an_operator_produces_crosses_to_a_reader_without_the_store() {
    let _guard = kernel_write_guard();
    let cases = json(CASES);
    let mut covered = std::collections::BTreeSet::new();
    for case in cases.as_array().expect("cases") {
        if case.get("refuses").is_some() {
            continue;
        }
        let op = case["op"].as_str().expect("op");
        let Ok(outputs) = evaluate(op, case.get("input")) else { continue };
        let mut handles = Vec::new();
        for (name, _) in case.get("expect").and_then(Json::as_object).into_iter().flat_map(|expect| expect.iter()) {
            if let Some(value) = outputs.get(name) {
                handles_of(value, &mut handles);
            }
        }
        for handle in handles {
            let owner = json(&render_scene_json(&handle));
            let mut from = 0;
            loop {
                let page = flow_extension_sdk::drawing_scene_page(&handle, from).expect("the owner holds its drawing");
                match flow_extension_sdk::accept_drawing_scene_page(&page) {
                    Some(next) => from = next,
                    None => break,
                }
            }
            dispose_drawing(&handle);
            let reader = json(&flow_extension_sdk::drawing_scene_json(&handle).expect("complete read"));
            assert_eq!(reader["nodes"], owner["nodes"], "{op}");
            covered.insert(op.to_string());
        }
    }
    assert!(covered.len() >= 50, "operators whose drawings crossed: {covered:?}");
}

#[test]
fn every_operator_is_described_translated_and_covered() {
    let cases = json(CASES);
    let cases = cases.as_array().expect("cases");
    let translations = json(TRANSLATIONS);
    let rows = rows();
    let unique = |values: Vec<&str>, what: &str| {
        let mut sorted = values.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), values.len(), "{what} is not unique: {values:?}");
    };
    unique(rows.iter().map(|row| row.id).collect(), "id");
    unique(rows.iter().map(|row| row.icon).collect(), "icon");
    assert_eq!(translations.as_object().expect("translations").iter().count(), rows.len());
    for row in rows.iter() {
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
fn a_built_path_grows_one_contour_and_closes() {
    let _guard = kernel_read_guard();
    let built = json(r#"{"drawing":{"$draw":"draw.path.close","input":{"drawing":{"$draw":"draw.path.arcTo","input":{"drawing":{"$draw":"draw.path.lineTo","input":{"drawing":{"$draw":"draw.path.move","input":{}}}},"x":0,"y":0,"sweep":180}}}}}"#);
    let output = evaluate("draw.inspect.count", Some(&built)).expect("count");
    assert_eq!(output.get("contours").map(plain).and_then(|count| count.as_f64()), Some(1.0));
}

#[test]
fn editing_an_outline_says_what_it_leaves_out_and_refuses_bare_text() {
    let _guard = kernel_read_guard();
    let dimension = json(r#"{"drawing":{"$draw":"draw.shape.dimension"}}"#);
    let output = evaluate("draw.path.reverse", Some(&dimension)).expect("reverse");
    let notices = output_notices(&output);
    assert_eq!(notices.iter().map(|found| found.notice.code.as_str()).collect::<Vec<_>>(), ["draw.path.look-left-out"]);
    let refused = evaluate("draw.path.lineTo", Some(&json(r#"{"drawing":{"$draw":"draw.text"}}"#))).expect_err("text has no outline").to_string();
    assert!(refused.contains("no outline") && refused.contains("keinen Umriss"), "{refused}");
}

#[test]
fn an_export_is_titled_with_the_escaped_group_name() {
    let _guard = kernel_read_guard();
    let input = json(r#"{"drawing":{"$draw":"draw.array.linear","input":{"drawing":{"$draw":"draw.group.named","input":{"drawings":[{"$draw":"draw.shape.rect"}],"name":"Tür & <Tor>"}}}}}"#);
    let output = evaluate("draw.export.svg", Some(&input)).expect("export");
    assert!(output.get("svg").map(plain).and_then(|svg| svg.as_str().map(str::to_string)).expect("svg").contains("><title>Tür &amp; &lt;Tor&gt;</title>"));
}

#[test]
fn a_bowtie_has_the_area_it_paints() {
    let _guard = kernel_read_guard();
    let bowtie = json(r#"{"drawing":{"$draw":"draw.shape.polygon","input":{"points":[{"x":0,"y":0},{"x":10,"y":10},{"x":10,"y":0},{"x":0,"y":10}]}}}"#);
    let area = evaluate("draw.inspect.area", Some(&bowtie)).expect("area").get("area").map(plain).and_then(|area| area.as_f64()).expect("area");
    assert!((area - 50.0).abs() < 1e-3, "{area}");
}

#[test]
fn a_shrink_keeps_the_parts_that_survive_and_says_what_vanished() {
    let _guard = kernel_read_guard();
    let input = json(r#"{"drawing":{"$draw":"draw.group.merge","input":{"a":{"$draw":"draw.shape.rect"},"b":{"$draw":"draw.shape.rect","input":{"x":20,"width":2,"height":2}}}},"distance":-2}"#);
    let output = evaluate("draw.path.offset", Some(&input)).expect("offset");
    let drawing = output.get("draw.drawing").and_then(Value::as_dictionary).expect("drawing");
    assert_eq!(summary(drawing).get("area").and_then(Json::as_f64), Some(36.0));
    let notices = output_notices(&output);
    assert_eq!(notices.len(), 1);
    assert!(notices[0].notice.text.de.contains("zusammenfallen"));
}

const STOCK: Grant = Grant { maximum_items: 1 << 20, maximum_copy_bytes: 128 << 20, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 };
const TURN: Grant = Grant { maximum_items: 1, maximum_copy_bytes: 4096, ..STOCK };
const TURNS: usize = 1 << 20;

fn caller() -> OriginalJobFixtureCaller {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(72), Generation(3), STOCK, || Some(1000), 8_000_000, 64_000_000);
    caller.retain_dispatch().expect("the dispatch is retained across turns");
    caller
}

fn admit(op: &str, inputs: &Json) -> Box<dyn OperatorJob> {
    let registry = ColdOwner::new(module_registry());
    let mut input = Some(inputs_of(op, Some(inputs)));
    let mut plan = OperatorPlanCursor::new();
    for _ in 0..TURNS {
        match registry.dispatch_job(op, &mut input, &mut plan, STOCK).expect("plan") {
            OperatorPlanStep::Working => {}
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => return job,
            _ => panic!("{op} must admit a job"),
        }
    }
    panic!("{op} never admitted its plan")
}

fn poll(job: &mut dyn OperatorJob, caller: &mut OriginalJobFixtureCaller) -> OperatorJobStep {
    let copy_bytes = job.next_step_copy_byte_demand().unwrap();
    let grant = Grant { maximum_copy_bytes: TURN.maximum_copy_bytes.max(copy_bytes), ..TURN };
    let mut polled = None;
    caller
        .refreshed_turn(grant, |cx| {
            cx.with_original_retirement(|cx| {
                cx.with_original_work_loan(1_000, 1500, |cx| {
                    let (step, receipt) = job.step(cx).unwrap();
                    assert!(receipt.fits(grant));
                    polled = Some(step);
                    Ok(())
                })
            })
        })
        .unwrap();
    polled.expect("the job was polled")
}

fn close(job: &mut dyn OperatorJob, caller: &mut OriginalJobFixtureCaller) {
    for _ in 0..TURNS {
        if job.terminal_is_empty() {
            return;
        }
        let copy_bytes = job.next_close_copy_byte_demand().unwrap();
        let grant = Grant { maximum_copy_bytes: TURN.maximum_copy_bytes.max(copy_bytes), ..TURN };
        let demand = RetirementDemand { copy_bytes, capacity_bytes: job.next_close_capacity_byte_demand(grant.maximum_copy_bytes).unwrap(), release_bytes: job.next_close_release_byte_demand().unwrap(), depth: job.next_close_depth_demand().unwrap() };
        caller.refreshed_turn(grant, |cx| cx.with_original_retirement(|cx| close_original_source_effect_step(cx, demand, |effect| job.close_step(effect)).map(|_| ()))).unwrap();
    }
    panic!("the job kept custody")
}

/// 🧵️ Every operator that runs as a staged job, over inputs long enough for several turns.
fn long_cases() -> [(&'static str, Json); 10] {
    [
        ("draw.array.linear", json(r#"{"drawing":{"$draw":"draw.shape.rect"},"count":100}"#)),
        ("draw.array.polar", json(r#"{"drawing":{"$draw":"draw.shape.rect","input":{"x":20}},"count":64}"#)),
        ("draw.array.grid", json(r#"{"drawing":{"$draw":"draw.shape.circle"},"columns":8,"rows":8}"#)),
        ("draw.arrange.align", json(r#"{"drawings":[{"$draw":"draw.shape.rect"},{"$draw":"draw.shape.circle","input":{"cx":30}}]}"#)),
        ("draw.arrange.distribute", json(r#"{"drawings":[{"$draw":"draw.shape.rect"},{"$draw":"draw.shape.rect","input":{"x":12}},{"$draw":"draw.shape.rect","input":{"x":40}}]}"#)),
        ("draw.path.simplify", json(r#"{"drawing":{"$draw":"draw.shape.grid"}}"#)),
        ("draw.inspect.area", json(r#"{"drawing":{"$draw":"draw.array.linear","input":{"drawing":{"$draw":"draw.shape.circle"},"count":20}}}"#)),
        ("draw.io.scene", json(r#"{"scene":"{\"drawing\":1,\"nodes\":[{\"group\":[{\"path\":\"M 0 0 L 2 0 L 2 2 Z\"},{\"path\":\"M 4 0 L 6 0 L 6 2 Z\"}]}]}"}"#)),
        ("draw.bool.union", json(r#"{"a":{"$draw":"draw.shape.circle"},"b":{"$draw":"draw.shape.circle","input":{"cx":4}}}"#)),
        ("draw.path.offset", json(r#"{"drawing":{"$draw":"draw.shape.circle","input":{"r":50}},"distance":-2}"#)),
    ]
}

#[test]
fn no_draw_operator_answers_inside_the_turn_that_asked() {
    let registry = ColdOwner::new(module_registry());
    assert_eq!(neural_engine::immediate_operators(&registry), Vec::<String>::new());
}

#[test]
fn an_announced_call_gives_what_direct_evaluation_gives() {
    let _guard = kernel_read_guard();
    for case in json(DIRECT).as_array().expect("cases") {
        let op = case.get("operator").and_then(Json::as_str).expect("operator");
        let inputs = case.get("input").expect("input");
        let expected = evaluate(op, Some(inputs)).expect("cold answer");
        let mut caller = caller();
        let mut job = admit(op, inputs);
        assert!(matches!(poll(job.as_mut(), &mut caller), OperatorJobStep::Working(_)), "{op} must be announced first");
        let output = (0..TURNS).find_map(|_| match poll(job.as_mut(), &mut caller) {
            OperatorJobStep::Working(_) => None,
            OperatorJobStep::Done(output) => Some(ColdOwner::new(output)),
            OperatorJobStep::Cancelled(_) => panic!("{op} cancelled without a request"),
        });
        close(job.as_mut(), &mut caller);
        assert_eq!(*output.expect("the call finishes"), *expected, "{op}");
        let stock = caller.stock();
        caller.retire(stock);
    }
}

#[test]
fn long_operators_run_as_jobs_with_progress_and_the_same_answer() {
    let _guard = kernel_read_guard();
    for (op, inputs) in long_cases() {
        let expected = evaluate(op, Some(&inputs)).expect("cold answer");
        let mut caller = caller();
        let mut job = admit(op, &inputs);
        let (mut last, mut working) = (job.progress(), 0);
        let output = (0..TURNS).find_map(|_| match poll(job.as_mut(), &mut caller) {
            OperatorJobStep::Working(progress) => {
                assert!(progress.units_done >= last.units_done && progress.units_total > progress.units_done, "{op}");
                last = progress;
                working += 1;
                None
            }
            OperatorJobStep::Done(output) => Some(ColdOwner::new(output)),
            OperatorJobStep::Cancelled(_) => panic!("{op} cancelled without a request"),
        });
        close(job.as_mut(), &mut caller);
        assert!(working > 2, "{op} answered after {working} turns");
        let measured = |output: &Dictionary| plain(output.get("draw.drawing").or_else(|| output.get("area")).expect("a drawing or an area"));
        assert_eq!(measured(&output.expect("the job finishes")), measured(&expected), "{op}");
        let stock = caller.stock();
        caller.retire(stock);
    }
}

#[test]
fn a_cancelled_long_operator_stops_and_releases_everything() {
    let _guard = kernel_read_guard();
    for (op, inputs) in long_cases() {
        let mut caller = caller();
        for cutoff in [0, 1, 3] {
            let mut job = admit(op, &inputs);
            for _ in 0..cutoff {
                assert!(matches!(poll(job.as_mut(), &mut caller), OperatorJobStep::Working(_)), "{op}");
            }
            job.cancel();
            assert!(matches!(poll(job.as_mut(), &mut caller), OperatorJobStep::Cancelled(_)), "{op}");
            close(job.as_mut(), &mut caller);
        }
        let stock = caller.stock();
        caller.retire(stock);
    }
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
    for row in rows().iter() {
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
 let fixture=semio_framework_pack_json::parse(include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🔐️scene-read/🔣️wire/🧪️tests/🔣️.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
 let mut store=DrawingStore::new();let rect=store.rect(0.0,0.0,30.0,10.0).unwrap();
 let styled=store.set_stroke(&rect,StrokeStyle{color:[0.0,0.0,0.0,1.0],width:1.0,cap:LineCap::Butt,join:LineJoin::Miter,dash:Vec::new()}).unwrap();
 let output=values::drawing_dict(&store,&styled,None).unwrap();
 drop(store); let other=DrawingStore::new(); assert!(other.flatten_scene_sync(&styled).is_err(),"remote component has no sender-local store entry");
 let wire=output.get("projection").and_then(Value::as_atom).and_then(Atom::as_str).unwrap();
 let view=flow_extension_sdk::decode_rectangle_projection(wire).expect("portable rectangle");
 assert_eq!([view.x,view.y,view.width,view.height],[0.0,0.0,30.0,10.0]);assert_eq!(view.stroke.unwrap().color,[0.0,0.0,0.0,1.0]);
 assert_eq!(wire,fixture.get("cases").and_then(|v|v.as_array()).and_then(|rows|rows.first()).and_then(|v|v.get("wire")).and_then(|v|v.as_str()).unwrap());
 output.retire_cold();
}

#[test]
fn packaged_descriptor_carries_the_registry_manifest() {
    let descriptor = json(include_str!("../../🧩️component/🔣️.json"));
    let live = json(&extension_manifest_json());
    let topics = descriptor.get("manifest").and_then(|manifest| manifest.get("topicContributions")).and_then(Json::as_array).expect("topics");
    assert_eq!(topics.len(), 1);
    for topic in topics {
        let packaged = json(topic.get("payload").and_then(|payload| payload.get("manifestJson")).and_then(Json::as_str).expect("manifest"));
        assert!(packaged == live, "the descriptor is stale: run `repo run @semio-tech/flow-extension-draw-rust:package`");
    }
}

#[test]
fn every_scene_page_receipt_is_the_allocation_its_reader_releases() {
    let _guard = kernel_write_guard();
    let points: Vec<[f64; 2]> = (0..4000).map(|index| [f64::from(index), f64::from(index % 7)]).collect();
    let handle = with_drawing_kernel(|store| store.polygon(&points).map_err(|error| EvalError::InvalidInput(error.to_string()))).expect("polygon").0;
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 256 };
    let (mut from, mut held, mut answers) = (0, 0, Vec::new());
    loop {
        let request = format!(r#"{{"drawScene":"{handle}","from":{from}}}"#);
        let (mut sequence, mut spent) = (0, semio_framework_value::RetainedCloneProgress::default());
        let step = {
            let mut cx = semio_framework_job::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(u64::MAX, u64::MAX, grant), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut spent);
            let answer = extension_guest::read_scene(request.as_bytes(), &mut cx);
            answer.expect("scene page")
        };
        assert_eq!(spent, step.retained_progress);
        assert_eq!(step.retained_progress.released_bytes, 0);
        held += step.retained_progress.retained_capacity_bytes;
        answers.push((step.retained_progress.retained_capacity_bytes, step.payload.expect("an admitted page")));
        let page = flow_extension_sdk::drawing_scene_page(&handle, from).expect("the owner holds its drawing");
        from += page.page.len();
        if from == page.total {
            break;
        }
    }
    dispose_drawing(&handle);
    assert!(answers.len() > 1, "the fixture spans several pages");
    for (receipt, payload) in answers {
        let ((), heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| drop(payload));
        assert_eq!(heap, (0, receipt));
        held -= heap.1;
    }
    assert_eq!(held, 0);
}
