//! 📐️ Layout check of the node rows: every widget kind, both languages, every level and forty zooms; no two rectangles overlap, every text is 11 to 20 px, stays inside its node and is never an empty ellipsis.

use semio_framework_pack_json::{parse, to_dsl_value, JsonMemberPolicy};
use semio_framework_value::FromValue;
use semio_os_infinite_board_dag_model::*;
use semio_os_infinite_directed_presentation::*;
use serde_json::Value;

const FIXTURE: &str = include_str!("../../🧫️fixtures/📐️layout-check/🔣️.json");
const LOCALES: [&str; 2] = ["en", "de"];
const LEVELS: [DagDrawLod; 6] = [DagDrawLod::Minimap, DagDrawLod::Overview, DagDrawLod::Compact, DagDrawLod::Normal, DagDrawLod::Detail, DagDrawLod::Micro];
const NORMAL_FLOOR: f64 = 0.8;

struct Case {
    name: String,
    node: DagNodeSpec,
    facts: DagNodeFacts,
    status: DagNodeEvalStatusKind,
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_string)
}

fn ports(value: &Value, key: &str) -> std::collections::BTreeMap<String, DagPortFacts> {
    value
        .get(key)
        .and_then(Value::as_object)
        .map(|entries| {
            entries
                .iter()
                .map(|(port, facts)| {
                    let found = DagPortFacts {
                        name: text(facts, "name"),
                        full_name: text(facts, "fullName"),
                        short: text(facts, "short"),
                        value: text(facts, "value"),
                        value_is_typed_text: facts.get("typed").and_then(Value::as_bool).unwrap_or(false),
                        item_count: facts.get("itemCount").and_then(Value::as_u64),
                        type_label: text(facts, "type"),
                        cardinality: text(facts, "cardinality"),
                        default: text(facts, "default"),
                    };
                    (port.clone(), found)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn control_kind(id: &str) -> DagControlKind {
    [DagControlKind::Slider, DagControlKind::Toggle, DagControlKind::Text, DagControlKind::Choice, DagControlKind::Colour, DagControlKind::Date, DagControlKind::Button]
        .into_iter()
        .find(|kind| kind.id() == id)
        .unwrap_or_else(|| panic!("unknown control {id}"))
}

fn facts(value: &Value) -> DagNodeFacts {
    DagNodeFacts {
        title: text(value, "title"),
        full_title: text(value, "fullTitle"),
        short_title: text(value, "shortTitle"),
        category: text(value, "category"),
        summary: text(value, "summary"),
        notice: text(value, "notice"),
        error: value.get("error").map(|error| DagErrorFact { message: text(error, "message").unwrap_or_default(), short: text(error, "short").unwrap_or_default(), persistent: error["persistent"].as_bool().unwrap_or(false) }),
        control: value.get("control").map(|control| DagControlFact { kind: control_kind(&text(control, "kind").unwrap_or_default()), value: text(control, "value").unwrap_or_default() }),
        inputs: ports(value, "inputs"),
        outputs: ports(value, "outputs"),
        mode: text(value, "mode"),
        shape: text(value, "shape").map(|id| DagNodeShape::from_id(&id).unwrap_or_else(|| panic!("unknown shape {id}"))),
        cluster: value.get("cluster").map(|cluster| DagClusterPicture { nodes: serde_json::from_value(cluster["nodes"].clone()).expect("cluster rectangles") }),
    }
}

fn status(id: Option<&str>) -> DagNodeEvalStatusKind {
    match id {
        Some("computing") => DagNodeEvalStatusKind::Computing,
        Some("error") => DagNodeEvalStatusKind::Error,
        Some("blocked") => DagNodeEvalStatusKind::Blocked,
        _ => DagNodeEvalStatusKind::Ok,
    }
}

fn zooms_and_cases(locale: &str) -> (Vec<f64>, Vec<Case>) {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture");
    let zooms = serde_json::from_value(fixture["zooms"].clone()).expect("zooms");
    let cases = fixture["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .map(|case| {
            let parsed = parse(&case["node"].to_string(), JsonMemberPolicy::Reject).expect("node json");
            let mut node = DagNodeSpec::from_value(to_dsl_value(&parsed)).unwrap_or_else(|error| panic!("{}: {error:?}", case["name"]));
            let facts = facts(&case["facts"][locale]);
            fit_node_size_with(&mut node, Some(&facts));
            Case { name: case["name"].as_str().expect("name").to_string(), node, facts, status: status(case["status"].as_str()) }
        })
        .collect();
    (zooms, cases)
}

fn rows_of(case: &Case, level: DagDrawLod, zoom: f64) -> Vec<DagTextRow> {
    dag_node_rows(DagRowInput { node: &case.node, facts: Some(&case.facts), level, zoom, status: case.status, ghost: false, attention: false })
}

fn overlap(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[2] - 0.02 && a[2] > b[0] + 0.02 && a[1] < b[3] - 0.02 && a[3] > b[1] + 0.02
}

#[test]
fn no_rectangle_overlaps_or_leaves_its_node() {
    let mut checked = 0usize;
    let mut failures = Vec::new();
    for locale in LOCALES {
        let (zooms, cases) = zooms_and_cases(locale);
        assert_eq!(zooms.len(), 40);
        assert!(cases.len() >= 25);
        for case in &cases {
            for &zoom in &zooms {
                for level in LEVELS {
                    let rows = rows_of(case, level, zoom);
                    let n = &case.node;
                    let node_box = [(n.x - n.width * 0.5) * zoom, (n.y - n.height * 0.5) * zoom, (n.x + n.width * 0.5) * zoom, (n.y + n.height * 0.5) * zoom];
                    for (index, row) in rows.iter().enumerate() {
                        checked += 1;
                        let at = format!("{locale} {} {} z{zoom} {} {:?}", case.name, level.label(), row.key, row.text);
                        let found = row.zoomed_box(zoom);
                        if found[0] < node_box[0] - 0.02 || found[1] < node_box[1] - 0.02 || found[2] > node_box[2] + 0.02 || found[3] > node_box[3] + 0.02 {
                            failures.push(format!("leaves node: {at} {found:?} {node_box:?}"));
                        }
                        if rows[..index].iter().any(|other| overlap(other.zoomed_box(zoom), found)) {
                            failures.push(format!("overlaps: {at}"));
                        }
                        if row.role.is_text() {
                            if !(11.0..=20.0).contains(&row.px) {
                                failures.push(format!("size {}: {at}", row.px));
                            }
                            if row.text.trim() == "…" || (row.text.is_empty() && row.role != DagRowRole::Control) {
                                failures.push(format!("empty: {at}"));
                            }
                            if row.role != DagRowRole::Control && (row.width - semio_framework_canvas::text::label_table_width(&row.text, row.px)).abs() > 1e-6 {
                                failures.push(format!("width: {at}"));
                            }
                        }
                    }
                    let mut keys: Vec<&str> = rows.iter().map(|row| row.key.as_str()).collect();
                    keys.sort_unstable();
                    keys.dedup();
                    if keys.len() != rows.len() {
                        failures.push(format!("duplicate key: {locale} {} {} z{zoom}", case.name, level.label()));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} of {checked} rows fail:\n{}", failures.len(), failures.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
    assert!(checked > 50_000, "only {checked} rows");
}

#[test]
fn every_level_keeps_what_it_promises() {
    let mut failures = Vec::new();
    for locale in LOCALES {
        let (zooms, cases) = zooms_and_cases(locale);
        for case in &cases {
            for &zoom in &zooms {
                let mix = dag_level_mix(zoom, true);
                let level = mix[0].0;
                let rows = rows_of(case, level, zoom);
                let has = |role: DagRowRole| rows.iter().any(|row| row.role == role);
                let at = format!("{locale} {} {} z{zoom}", case.name, level.label());
                if case.status == DagNodeEvalStatusKind::Error && zoom >= 0.4 && !has(DagRowRole::Badge) {
                    failures.push(format!("no status badge: {at}"));
                }
                if level >= DagDrawLod::Compact && !has(DagRowRole::Title) && !has(DagRowRole::Icon) {
                    failures.push(format!("no title or icon: {at}"));
                }
                if zoom < NORMAL_FLOOR {
                    continue;
                }
                if !has(DagRowRole::Title) {
                    failures.push(format!("no title: {at}"));
                }
                if case.facts.error.as_ref().is_some_and(|error| error.persistent) && !has(DagRowRole::Error) {
                    failures.push(format!("no missing extension text: {at}"));
                }
                for port in case.node.inputs().iter().chain(case.node.outputs()).filter(|port| port.resolved == Some(false)) {
                    if !rows.iter().any(|row| row.role == DagRowRole::Port && row.port.as_deref() == Some(port.id.as_str()) && row.text.ends_with('?') && row.tone == DagRowTone::Error) {
                        failures.push(format!("unresolved port {} unmarked: {at}", port.id));
                    }
                }
                for port in case.node.inputs().iter().chain(case.node.outputs()) {
                    if !rows.iter().any(|row| row.role == DagRowRole::Port && row.port.as_deref() == Some(port.id.as_str())) {
                        failures.push(format!("no label for port {}: {at}", port.id));
                    }
                }
                if (case.facts.control.is_some() || matches!(case.node.kind, DagNodeKind::Slider { .. } | DagNodeKind::Select { .. } | DagNodeKind::Note { .. })) && !has(DagRowRole::Control) {
                    failures.push(format!("no control: {at}"));
                }
                if level >= DagDrawLod::Detail {
                    if case.facts.error.is_some() && !has(DagRowRole::Error) {
                        failures.push(format!("no error text: {at}"));
                    }
                    for port in case.node.outputs() {
                        let carries = case.facts.output(&port.id).is_some_and(|facts| facts.value.is_some() || facts.item_count.is_some());
                        if carries && !rows.iter().any(|row| row.role == DagRowRole::Value && row.port.as_deref() == Some(port.id.as_str())) {
                            failures.push(format!("no value beside {}: {at}", port.id));
                        }
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} missing:\n{}", failures.len(), failures.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn every_shape_has_its_own_silhouette_and_glyph_and_shows_it_at_every_level() {
    let mut drawings = std::collections::BTreeSet::new();
    let mut silhouettes = std::collections::BTreeSet::new();
    for shape in DAG_NODE_SHAPES {
        assert_eq!(DagNodeShape::from_id(shape.id()), Some(shape));
        assert!(drawings.insert(format!("{:?}", dag_shape_glyph(shape))), "{} shares its glyph", shape.id());
        silhouettes.insert(format!("{:?}{:?}", dag_shape_outline(shape, [0.0, 0.0, 120.0, 80.0], 8.0), dag_shape_lines(shape, [0.0, 0.0, 120.0, 80.0], 8.0)));
        assert!(dag_shape_glyph(shape).iter().flat_map(|line| line.iter()).all(|&(x, y)| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)), "{}", shape.id());
    }
    assert!(silhouettes.len() >= 10, "only {} silhouettes", silhouettes.len());
    let (_, cases) = zooms_and_cases("en");
    for case in &cases {
        let shape = dag_node_shape(&case.node, Some(&case.facts));
        for (level, zoom) in LEVELS.into_iter().zip([0.25, 0.5, 0.7, 1.0, 2.0, 3.0]) {
            let rows = rows_of(case, level, zoom);
            let named = format!("{DAG_SHAPE_ICON_PREFIX}{}", shape.id());
            if shape != DagNodeShape::Operator && !(shape == DagNodeShape::Cluster && level == DagDrawLod::Minimap) {
                assert!(rows.iter().any(|row| row.role == DagRowRole::Icon && row.text == named), "{} shows no {} glyph at {}", case.name, shape.id(), level.label());
            }
        }
    }
}

#[test]
fn footprint_stays_within_its_widths_and_never_depends_on_zoom() {
    for locale in LOCALES {
        let (_, cases) = zooms_and_cases(locale);
        for case in &cases {
            assert!((DAG_MIN_NODE_WIDTH..=DAG_MAX_NODE_WIDTH).contains(&case.node.width), "{} width {}", case.name, case.node.width);
            let mut again = case.node.clone();
            fit_node_size_with(&mut again, Some(&case.facts));
            assert_eq!((again.width, again.height), (case.node.width, case.node.height), "{}", case.name);
        }
    }
}

#[test]
fn text_size_is_one_continuous_clamped_function_of_zoom() {
    let mut previous = dag_text_px(0.05);
    for step in 5..=800 {
        let zoom = f64::from(step) / 100.0;
        let px = dag_text_px(zoom);
        assert!((11.0..=20.0).contains(&px));
        assert!(px >= previous && px - previous <= 14.0 * 0.01 + 1e-9, "jump at {zoom}");
        assert!((dag_secondary_px(zoom) - (px * 0.85).max(11.0)).abs() < 1e-9);
        previous = px;
    }
}

#[test]
fn levels_cross_fade_on_both_sides_of_each_boundary_unless_motion_is_reduced() {
    for (below, boundary) in [0.40, 0.60, 0.80, 1.50, 2.75].into_iter().enumerate() {
        assert_eq!(dag_level_mix(boundary - 0.06, false), vec![(LEVELS[below], 1.0)]);
        assert_eq!(dag_level_mix(boundary + 0.06, false), vec![(LEVELS[below + 1], 1.0)]);
        let middle = dag_level_mix(boundary, false);
        assert_eq!(middle.iter().map(|(level, _)| *level).collect::<Vec<_>>(), vec![LEVELS[below], LEVELS[below + 1]]);
        assert!(middle.iter().all(|(_, opacity)| (opacity - 0.5).abs() < 1e-6));
        assert_eq!(dag_level_mix(boundary, true), vec![(LEVELS[below + 1], 1.0)]);
    }
}

#[test]
fn published_rows_use_the_fields_of_the_contract() {
    const CONTRACT: &str = include_str!("../../🧫️fixtures/🏷️node-rows/🔣️.json");
    let contract: Value = serde_json::from_str(CONTRACT).expect("contract");
    let examples = contract["labels"].as_array().expect("labels");
    let keys = |row: &Value| row.as_object().expect("row").keys().cloned().collect::<std::collections::BTreeSet<_>>();
    let allowed: std::collections::BTreeSet<String> = examples.iter().flat_map(keys).collect();
    let required = examples.iter().map(keys).reduce(|a, b| a.intersection(&b).cloned().collect()).expect("examples");
    let (_, cases) = zooms_and_cases("en");
    for case in &cases {
        for row in rows_of(case, DagDrawLod::Detail, 2.0) {
            let published: Value = serde_json::from_str(&semio_framework_pack_json::to_string(&dag_text_row_value(&row))).expect("row json");
            let found = keys(&published);
            assert!(found.is_superset(&required) && found.is_subset(&allowed), "{}: {found:?}", case.name);
        }
    }
}

#[test]
fn every_category_colour_has_three_to_one_contrast_on_every_canvas() {
    let linear = |channel: u8| {
        let value = f64::from(channel) / 255.0;
        if value <= 0.040_45 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    let luminance = |r: f64, g: f64, b: f64| 0.2126 * r + 0.7152 * g + 0.0722 * b;
    for palette in [&ui_styling::BOARD_LIGHT, &ui_styling::BOARD_DARK, &ui_styling::BOARD_MONO_LIGHT, &ui_styling::BOARD_MONO_DARK] {
        let [r, g, b, _] = palette.raster_clear.map(f64::from);
        let ground = luminance(r, g, b);
        for name in (0..32).map(|index| format!("category-{index}")) {
            let color = dag_category_color(Some(&name)).to_rgba8();
            let ink = luminance(linear(color.r), linear(color.g), linear(color.b));
            let contrast = (ink.max(ground) + 0.05) / (ink.min(ground) + 0.05);
            assert!(contrast >= 3.0, "{name}: {contrast:.2}");
        }
    }
}

#[test]
fn a_missing_extension_is_named_in_every_language_that_has_words() {
    let en = dag_extension_missing_error("en", "math").expect("english");
    let de = dag_extension_missing_error("de", "math").expect("german");
    assert_eq!((en.message.as_str(), de.message.as_str()), ("extension missing: math", "Erweiterung fehlt: math"));
    assert!(en.persistent && de.persistent);
    assert!(dag_extension_missing_error("xx", "math").is_none());
}
