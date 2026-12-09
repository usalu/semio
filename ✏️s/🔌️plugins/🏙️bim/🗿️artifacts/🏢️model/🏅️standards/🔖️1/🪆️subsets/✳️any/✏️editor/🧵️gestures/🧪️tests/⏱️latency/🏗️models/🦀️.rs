//! 🏗️ The two models of the latency suite, built from the bundled house asset as JSON and decoded through the snapshot's own decoder: the small one is the house, the large one replaces the house elements by a deterministic lattice of storeys.

use semio_framework_pack_json::{JsonMemberPolicy, from_json_str};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

const HOUSE: &str = include_str!("../../../../../🖼️assets/🏡️house/📸️snapshot.json");

const CLEARED: &[&str] = &[
    "walls", "openings", "columns", "beams", "slabs", "curtain_walls", "roofs", "stairs", "railings", "spaces", "ceilings", "components", "component_overrides", "mep_elements", "wall_sweeps", "ramps", "properties", "classifications",
    "space_conditions", "dimensions", "tags", "text_notes", "leaders", "clash_sets", "issues", "issue_comments", "storeys", "grids",
];

/// 🧱️ A built model: the decoded snapshot and how many elements of each kind it holds.
pub struct Built {
    pub snapshot: ModelSnapshot,
    pub counts: BTreeMap<String, usize>,
}

fn table<'a>(root: &'a mut Map<String, Value>, key: &str) -> &'a mut Map<String, Value> {
    root.get_mut(key).and_then(Value::as_object_mut).unwrap_or_else(|| panic!("the house asset holds the table `{key}`"))
}

fn template(root: &Map<String, Value>, key: &str, id: &str) -> Value {
    root.get(key).and_then(|table| table.get(id)).cloned().unwrap_or_else(|| panic!("the house asset holds `{key}.{id}`"))
}

fn point(at: [f64; 2]) -> Value {
    json!({"x": at[0], "y": at[1]})
}

fn line(from: [f64; 2], to: [f64; 2]) -> Value {
    json!({"Line": {"start": point(from), "end": point(to)}})
}

fn ring(corners: &[[f64; 2]]) -> Value {
    Value::Array(corners.iter().map(|corner| json!({"point": point(*corner), "bulge": 0})).collect())
}

fn derived(template: &Value, fields: &[(&str, Value)]) -> Value {
    let mut row = template.clone();
    for (key, value) in fields {
        row[*key] = value.clone();
    }
    row
}

fn number(spec: &Value, key: &str) -> f64 {
    spec[key].as_f64().unwrap_or_else(|| panic!("the lattice names `{key}`"))
}

fn count(spec: &Value, key: &str) -> usize {
    spec[key].as_u64().unwrap_or_else(|| panic!("the lattice names `{key}`")) as usize
}

/// 🆔️ The id of the storey at `level`: the ground storey keeps the house id.
pub fn storey_id(level: usize) -> String {
    if level == 0 { "st-ground".to_string() } else { format!("st-{level:02}") }
}

struct Templates {
    wall: Value,
    window: Value,
    door: Value,
    column: Value,
    beam: Value,
    slab: Value,
    component: Value,
    space: Value,
    grid: Value,
    plan: Value,
    storey: Value,
}

fn templates(root: &Map<String, Value>) -> Templates {
    Templates {
        wall: template(root, "walls", "w-g-south"),
        window: template(root, "openings", "o-g-living"),
        door: template(root, "openings", "o-g-entry"),
        column: template(root, "columns", "c-b-support"),
        beam: template(root, "beams", "bm-b-support"),
        slab: template(root, "slabs", "sl-g"),
        component: template(root, "components", "cmp-chair-1"),
        space: template(root, "spaces", "sp-g1"),
        grid: template(root, "grids", "g-a"),
        plan: template(root, "views", "v-plan-st-ground"),
        storey: template(root, "storeys", "st-ground"),
    }
}

fn curtain_wall(storey: &str, name: &str, from: [f64; 2], to: [f64; 2]) -> Value {
    json!({"storey": storey, "curtain_wall_type": "cwt-latency", "axis": line(from, to), "base_offset": 0, "top": {"StoreyTop": {"offset": 0}}, "phase": "New", "name": name})
}

fn lattice(root: &mut Map<String, Value>, spec: &Value, storeys: usize) {
    let (rows, columns, bay, height) = (count(spec, "rows"), count(spec, "columns"), number(spec, "bay"), number(spec, "storeyHeight"));
    let sample = templates(root);
    for key in CLEARED {
        if let Some(Value::Object(rows)) = root.get_mut(*key) {
            rows.clear();
        }
    }
    let plan_views: Vec<String> = table(root, "views").iter().filter(|(_, view)| view.get("storey").is_some()).map(|(id, _)| id.clone()).collect();
    for id in &plan_views {
        table(root, "views").remove(id);
    }
    table(root, "viewports").retain(|_, viewport| viewport.get("view").and_then(Value::as_str).is_none_or(|view| !plan_views.iter().any(|plan| plan == view)));
    let (width, depth) = (columns as f64 * bay, rows as f64 * bay);
    for column in 0..=columns {
        let id = format!("g-v-{column:03}");
        table(root, "grids").insert(id, derived(&sample.grid, &[("label", json!(format!("V{column}"))), ("start", point([column as f64 * bay, -1.0])), ("end", point([column as f64 * bay, depth + 1.0]))]));
    }
    for row in 0..=rows {
        let id = format!("g-h-{row:03}");
        table(root, "grids").insert(id, derived(&sample.grid, &[("label", json!(format!("H{row}"))), ("start", point([-1.0, row as f64 * bay])), ("end", point([width + 1.0, row as f64 * bay]))]));
    }
    for level in 0..storeys {
        let storey = storey_id(level);
        table(root, "storeys").insert(storey.clone(), derived(&sample.storey, &[("name", json!(format!("Level {level}"))), ("level", json!(level)), ("height", json!(height))]));
        table(root, "views").insert(format!("v-plan-{storey}"), derived(&sample.plan, &[("name", json!(format!("Plan {storey}"))), ("storey", json!(storey))]));
        let (mut horizontal, mut vertical) = (Vec::new(), Vec::new());
        for row in 0..=rows {
            for column in 0..columns {
                let (id, x, y) = (format!("h-{level:02}-{row:03}-{column:03}"), column as f64 * bay, row as f64 * bay);
                table(root, "walls").insert(id.clone(), derived(&sample.wall, &[("storey", json!(storey)), ("axis", line([x, y], [x + bay, y])), ("name", json!(id))]));
                horizontal.push(id);
            }
        }
        for column in 0..=columns {
            for row in 0..rows {
                let (id, x, y) = (format!("v-{level:02}-{column:03}-{row:03}"), column as f64 * bay, row as f64 * bay);
                table(root, "walls").insert(id.clone(), derived(&sample.wall, &[("storey", json!(storey)), ("axis", line([x, y], [x, y + bay])), ("name", json!(id))]));
                vertical.push(id);
            }
        }
        for (at, host) in horizontal.iter().step_by(count(spec, "windowEvery")).take(count(spec, "windowsPerStorey")).enumerate() {
            table(root, "openings").insert(format!("o-w-{level:02}-{at:03}"), derived(&sample.window, &[("host", json!(host)), ("offset", json!(bay / 2.0 - 0.5)), ("name", json!(format!("Window {level}.{at}")))]));
        }
        for (at, host) in vertical.iter().step_by(count(spec, "doorEvery")).take(count(spec, "doorsPerStorey")).enumerate() {
            table(root, "openings").insert(format!("o-d-{level:02}-{at:03}"), derived(&sample.door, &[("host", json!(host)), ("offset", json!(bay / 2.0 - 0.5)), ("name", json!(format!("Door {level}.{at}")))]));
        }
        let step = count(spec, "columnEvery");
        for row in (0..=rows).step_by(step) {
            for column in (0..=columns).step_by(step) {
                let id = format!("c-{level:02}-{row:03}-{column:03}");
                table(root, "columns").insert(id.clone(), derived(&sample.column, &[("storey", json!(storey)), ("position", point([column as f64 * bay, row as f64 * bay])), ("name", json!(id))]));
            }
        }
        for at in 0..count(spec, "beamsPerStorey").min(columns) {
            let x = at as f64 * bay;
            table(root, "beams").insert(format!("bm-{level:02}-{at:03}"), derived(&sample.beam, &[("storey", json!(storey)), ("axis", line([x, bay / 2.0], [x + bay, bay / 2.0])), ("name", json!(format!("Beam {level}.{at}")))]));
        }
        for at in 0..count(spec, "curtainWallsPerStorey") {
            let x = at as f64 * bay;
            table(root, "curtain_walls").insert(format!("cw-{level:02}-{at:02}"), curtain_wall(&storey, &format!("Facade {level}.{at}"), [x, -2.0], [x + bay, -2.0]));
        }
        for at in 0..count(spec, "componentsPerStorey") {
            let position = point([(at % columns) as f64 * bay + bay / 2.0, bay - 0.6]);
            table(root, "components").insert(format!("cmp-{level:02}-{at:02}"), derived(&sample.component, &[("storey", json!(storey)), ("position", position), ("name", json!(format!("Chair {level}.{at}")))]));
        }
        for at in 0..count(spec, "spacesPerStorey") {
            let seed = point([(at % columns) as f64 * bay + bay / 2.0, (at / columns) as f64 * bay + bay / 2.0]);
            table(root, "spaces").insert(format!("sp-{level:02}-{at:02}"), derived(&sample.space, &[("storey", json!(storey)), ("number", json!(format!("{level}.{:02}", at + 1))), ("name", json!(format!("Room {level}.{at}"))), ("boundary", json!({"Bounded": {"seed": seed}}))]));
        }
        table(root, "slabs").insert(format!("sl-{level:02}"), derived(&sample.slab, &[("storey", json!(storey)), ("boundary", ring(&[[0.0, 0.0], [width, 0.0], [width, depth], [0.0, depth]])), ("holes", json!([])), ("name", json!(format!("Slab {level}")))]));
    }
}

fn extras(root: &mut Map<String, Value>, spec: &Value) {
    let beam = template(root, "beams", "bm-b-support");
    for segment in spec["beams"].as_array().into_iter().flatten() {
        let (from, to) = (pair(&segment["from"]), pair(&segment["to"]));
        let id = segment["id"].as_str().unwrap_or_default();
        table(root, "beams").insert(id.to_string(), derived(&beam, &[("storey", segment["storey"].clone()), ("axis", line(from, to)), ("name", json!(id))]));
    }
    for segment in spec["curtainWalls"].as_array().into_iter().flatten() {
        let id = segment["id"].as_str().unwrap_or_default();
        table(root, "curtain_walls").insert(id.to_string(), curtain_wall(segment["storey"].as_str().unwrap_or_default(), id, pair(&segment["from"]), pair(&segment["to"])));
    }
}

fn pair(value: &Value) -> [f64; 2] {
    [value[0].as_f64().unwrap_or_default(), value[1].as_f64().unwrap_or_default()]
}

/// 🏗️ Builds the model of `spec` (a `models.<name>` row of the scenarios); `storeys` overrides the lattice height when given.
pub fn build(spec: &Value, storeys: Option<usize>) -> Built {
    let mut document: Value = serde_json::from_str(HOUSE).expect("the house asset is JSON");
    let root = document.as_object_mut().expect("the house asset is an object");
    let dropped: Vec<String> = spec["dropViews"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
    for id in &dropped {
        table(root, "views").remove(id);
    }
    table(root, "viewports").retain(|_, viewport| viewport.get("view").and_then(Value::as_str).is_none_or(|view| !dropped.iter().any(|id| id == view)));
    table(root, "curtain_wall_types").insert("cwt-latency".into(), json!({"name": "Latency facade", "u_grid": {"Spacing": {"spacing": 1.5}}, "v_grid": {"Spacing": {"spacing": 1.4}}, "interior_mullion": {"Rectangle": {"width": 0.05, "depth": 0.1}}, "border_mullion": {"Rectangle": {"width": 0.05, "depth": 0.1}}, "panel": "Glass", "panel_material": "m-glass", "mullion_material": "m-steel"}));
    if let Some(lattice_spec) = spec.get("lattice") {
        lattice(root, lattice_spec, storeys.unwrap_or_else(|| count(lattice_spec, "storeys")));
    }
    extras(root, &spec["extras"]);
    let text = serde_json::to_string(&document).expect("the model serialises");
    let snapshot: ModelSnapshot = from_json_str(&text, JsonMemberPolicy::Reject).expect("the generated model decodes");
    let counts = BTreeMap::from([
        ("storeys".to_string(), snapshot.storeys.len()),
        ("walls".to_string(), snapshot.walls.len()),
        ("openings".to_string(), snapshot.openings.len()),
        ("columns".to_string(), snapshot.columns.len()),
        ("beams".to_string(), snapshot.beams.len()),
        ("slabs".to_string(), snapshot.slabs.len()),
        ("curtain_walls".to_string(), snapshot.curtain_walls.len()),
        ("components".to_string(), snapshot.components.len()),
        ("spaces".to_string(), snapshot.spaces.len()),
        ("grids".to_string(), snapshot.grids.len()),
    ]);
    Built { snapshot, counts }
}
