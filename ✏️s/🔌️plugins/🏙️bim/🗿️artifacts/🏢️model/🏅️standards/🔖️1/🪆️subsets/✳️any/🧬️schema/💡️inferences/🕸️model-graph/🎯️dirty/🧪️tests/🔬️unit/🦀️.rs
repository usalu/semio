use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelNode;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::{SolidFamily, SolidKey};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::plan::element_storey;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::OpeningKind;
#[allow(unused_imports)]
use protocol::TouchedPaths;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::compute::dependency;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelInferenceSession;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::dirty::touched;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use protocol::{DiffRegions, Inference};
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_framework_value::DslValue;
use serde_json::Value;
use std::collections::BTreeMap;

/// 🧫️ The committed model snapshots at the given fixture paths, read when a test runs so the language-neutral JSON stays out of the compiled source closure.
fn fixtures<const N: usize>(paths: [&'static str; N]) -> [(&'static str, &'static str); N] {
    paths.map(|path| {
        let file = format!("{}/{path}/📸️snapshot/🔣️.json", concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../../🧪️tests/🧫️fixtures"));
        (path, &*Box::leak(std::fs::read_to_string(&file).unwrap_or_else(|error| panic!("{file}: {error}")).into_boxed_str()))
    })
}

static SOUNDNESS: std::sync::LazyLock<[(&str, &str); 9]> = std::sync::LazyLock::new(|| fixtures([
    "🏗️ifc/🏠️house",
    "🏗️ifc/🔲️ceilings",
    "💡️inferences/⚠️diagnostics/💥️defects",
    "💡️inferences/🎨️finishes/🏡️rooms",
    "💡️inferences/🏘️zones/🏡️zoning",
    "💡️inferences/🛝️ramp-runs/🏞️ramps",
    "💡️inferences/🪜️stair-runs/🪜️flights",
    "💡️inferences/🪟️opening-frames/🏡️placed",
    "💡️inferences/🪧️annotation-layout/🏠️room",
]));

static EQUALITY: std::sync::LazyLock<[(&str, &str); 3]> = std::sync::LazyLock::new(|| fixtures(["🏗️ifc/🏠️house", "🏗️ifc/🔲️ceilings", "💡️inferences/🪧️annotation-layout/🏠️room"]));

fn snapshot_of(value: &Value) -> Option<ModelSnapshot> {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).ok()
}

fn perturb(value: &mut Value, strings: bool) {
    match value {
        Value::Number(number) => {
            let next = match (number.as_i64(), number.as_f64()) {
                (Some(whole), _) => Some(Value::from(whole + 1)),
                (None, Some(real)) => Some(Value::from(real + 1.0)),
                _ => None,
            };
            if let Some(next) = next {
                *value = next;
            }
        }
        Value::Bool(flag) => *flag = !*flag,
        Value::String(text) if strings => text.push('~'),
        Value::Array(items) => items.iter_mut().for_each(|item| perturb(item, strings)),
        Value::Object(members) => members.values_mut().for_each(|member| perturb(member, strings)),
        _ => {}
    }
}

fn edited(base: &Value, collection: &str, edit: impl FnOnce(&mut serde_json::Map<String, Value>)) -> Option<ModelSnapshot> {
    let mut json = base.clone();
    edit(json[collection].as_object_mut().expect("a collection of rows"));
    snapshot_of(&json)
}

/// 🧬️ The rows of `base` that get variants: `(collection, id)`, without building any snapshot.
fn variant_rows(base: &Value) -> Vec<(String, String)> {
    base.as_object().into_iter().flatten().filter(|(name, _)| name.as_str() != "project").flat_map(|(collection, rows)| rows.as_object().into_iter().flat_map(|rows| rows.keys()).map(move |id| (collection.clone(), id.clone()))).collect()
}

/// 🧬️ The delete, create and perturb variants of the given rows, built when asked for so a window of rows holds only its own snapshots.
fn variants_of(base: &Value, rows: &[(String, String)]) -> Vec<(String, ModelSnapshot)> {
    let mut found = Vec::new();
    for (collection, id) in rows {
        let deleted = edited(base, collection, |rows| {
            rows.remove(id);
        });
        let created = edited(base, collection, |rows| {
            rows.insert(format!("{id}~new"), rows[id].clone());
        });
        let perturbed = [true, false].into_iter().find_map(|strings| edited(base, collection, |rows| rows.get_mut(id).into_iter().for_each(|row| perturb(row, strings))));
        for (what, variant) in [("delete", deleted), ("create", created), ("perturb", perturbed)] {
            found.extend(variant.map(|variant| (format!("{what} {collection}/{id}"), variant)));
        }
    }
    found
}

/// ⚡️ Runs `work` over `rows` split across all cores and returns the parts in order; a panic of a worker is raised again unchanged.
fn in_parallel<T: Send>(rows: &[(String, String)], work: impl Fn(&[(String, String)]) -> T + Sync) -> Vec<T> {
    let width = std::thread::available_parallelism().map_or(1, usize::from);
    let part = rows.len().div_ceil(width).max(1);
    std::thread::scope(|scope| {
        let work = &work;
        let workers: Vec<_> = rows.chunks(part).map(|chunk| scope.spawn(move || work(chunk))).collect();
        workers.into_iter().map(|worker| worker.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))).collect()
    })
}

fn dependencies(snapshot: &ModelSnapshot) -> BTreeMap<ModelNode, DslValue> {
    semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::plan::build(snapshot, semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::kinds::closure(semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::kinds::ALL)).into_iter().map(|step| (step.key.clone(), dependency(snapshot, &step.key))).collect()
}

fn json_of(snapshot: &ModelSnapshot) -> Value {
    serde_json::from_str(&semio_framework_pack_json::to_json_string(snapshot)).expect("a snapshot prints as JSON")
}

fn entry(tag: &str, row: &Value) -> Value {
    serde_json::json!({ "entry": tag, "value": row })
}

fn between(base: &ModelSnapshot, other: &ModelSnapshot) -> ModelDiff {
    let (before, after) = (json_of(base), json_of(other));
    let mut diff = serde_json::Map::new();
    let names: std::collections::BTreeSet<&String> = before.as_object().into_iter().chain(after.as_object()).flat_map(|collections| collections.keys()).filter(|name| name.as_str() != "project").collect();
    for collection in names {
        let (old, new) = (before[collection].as_object().cloned().unwrap_or_default(), after[collection].as_object().cloned().unwrap_or_default());
        let mut delta = serde_json::Map::new();
        old.keys().filter(|id| !new.contains_key(*id)).for_each(|id| {
            delta.insert(id.clone(), serde_json::json!({ "entry": "Deleted" }));
        });
        for (id, row) in &new {
            match old.get(id) {
                None => delta.insert(id.clone(), entry("Created", row)),
                Some(known) if known != row => delta.insert(id.clone(), entry("Replaced", row)),
                Some(_) => None,
            };
        }
        if !delta.is_empty() {
            diff.insert(collection.to_string(), Value::Object(delta));
        }
    }
    from_json_str(&Value::Object(diff).to_string(), JsonMemberPolicy::Reject).expect("the delta decodes")
}

#[test]
fn a_node_whose_dependency_a_diff_changed_is_always_reported_touched() {
    let mut checked = 0;
    for (name, text) in *SOUNDNESS {
        let json: Value = serde_json::from_str(text).expect("the fixture is JSON");
        let base = snapshot_of(&json).expect("the fixture decodes");
        let before = dependencies(&base);
        let rows = variant_rows(&json);
        checked += in_parallel(&rows, |rows| {
            let mut checked = 0;
            for (what, variant) in variants_of(&json, rows) {
                let diff = between(&base, &variant);
                let touches = diff.touches();
                for step in semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::plan::build(&variant, semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::kinds::closure(semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::kinds::ALL)) {
                    let Some(old) = before.get(&step.key) else { continue };
                    checked += 1;
                    if !touched(&variant, &step.key, &touches) {
                        assert_eq!(&dependency(&variant, &step.key), old, "{name}: {what}: the dependency of {:?} changed but the diff regions {:?} do not reach it", step.key, touches.paths);
                    }
                }
            }
            checked
        }).into_iter().sum::<usize>();
    }
    assert!(checked > 1_000, "the law was exercised on {checked} (node, edit) pairs");
}

/// ⚡️ The fresh inference of every variant of one window, made on all cores: the references are independent, only the session replay is sequential.
fn fresh_of(window: &[(String, ModelSnapshot)]) -> Vec<Option<ModelInference>> {
    let width = std::thread::available_parallelism().map_or(1, usize::from);
    let part = window.len().div_ceil(width).max(1);
    std::thread::scope(|scope| {
        let workers: Vec<_> = window.chunks(part).map(|rows| scope.spawn(move || rows.iter().map(|(_, variant)| ModelInference::infer(variant).ok()).collect::<Vec<_>>())).collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("a fresh inference does not panic")).collect()
    })
}

const WINDOW: usize = 64;

#[test]
fn an_incremental_update_equals_a_fresh_inference_after_every_row_edit_and_back() {
    for (name, text) in *EQUALITY {
        let json: Value = serde_json::from_str(text).expect("the fixture is JSON");
        let base = snapshot_of(&json).expect("the fixture decodes");
        let fresh_base = ModelInference::infer(&base).expect("infers");
        let mut session = ModelInferenceSession::new();
        session.update(&base, &ModelDiff::default());
        assert_eq!(session.inference(), &fresh_base, "{name}: the first update");
        let mut served = 0;
        for rows in variant_rows(&json).chunks(WINDOW.div_ceil(3)) {
            let window: Vec<(String, ModelSnapshot)> = in_parallel(rows, |rows| variants_of(&json, rows)).into_iter().flatten().collect();
            let window = window.as_slice();
            for ((what, variant), fresh) in window.iter().zip(fresh_of(window)) {
                let Some(fresh) = fresh else { continue };
                let updated = session.update(variant, &between(&base, variant)).clone();
                assert_eq!(updated, fresh, "{name}: {what}");
                served += session.report().carried;
                assert_eq!(session.update(&base, &between(variant, &base)), &fresh_base, "{name}: {what}, undone");
            }
        }
        assert!(served > 0, "{name}: the updates carried nodes instead of walking them");
    }
}
