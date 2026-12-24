//! 🧪️ The layer fixture `🧫️fixtures/🗂️layers`: the layer mutations, their inverses and what layers do to display and picking.

use crate::CadMutation;
use protocol::{ColdMutation, Mutation};
use semio_s_artifact_cad_cad_model::geometry::{cad_presented_objects, CadObject};
use semio_s_artifact_cad_cad_model::snapshot::{empty_cad_snapshot, CadLayer, CadSnapshot};

const FIXTURE: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🗂️layers/🔣️.json");

fn rows<T: semio_framework_value::FromValue>(key: &str) -> Vec<T> {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("layer fixture");
    fixture[key].as_array().expect(key).iter().map(|row| semio_framework_pack_json::from_json_str(&row.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect(key)).collect()
}

fn applied(base: &CadSnapshot, mutation: &CadMutation) -> CadSnapshot {
    protocol::apply_diff_cold(mutation.diff(base).diff(), base).expect("layer mutation applies")
}

#[test]
fn the_layer_mutations_build_the_expected_layers_and_undo_to_none() {
    let mut snapshot = empty_cad_snapshot();
    let mut undo = Vec::new();
    for mutation in rows::<CadMutation>("mutations") {
        undo.push(mutation.inverse(&snapshot).expect("inverse"));
        snapshot = applied(&snapshot, &mutation);
    }
    assert_eq!(snapshot.layers, rows::<CadLayer>("expectedLayers"));
    for steps in undo.into_iter().rev() {
        for step in steps {
            snapshot = applied(&snapshot, &step);
        }
    }
    assert_eq!(snapshot, empty_cad_snapshot());
}

#[test]
fn layers_hide_lock_and_colour_the_objects_that_name_them() {
    let layers = rows::<CadLayer>("expectedLayers");
    let objects = rows::<CadObject>("objects");
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("layer fixture");
    for ((object, shown), expected) in objects.iter().zip(cad_presented_objects(&objects, &layers)).zip(fixture["presented"].as_array().expect("presented")) {
        assert_eq!(object.id, expected["id"]);
        assert_eq!(shown.visible, expected["visible"], "{}", object.id);
        assert_eq!(shown.locked, expected["locked"], "{}", object.id);
        assert_eq!(object.is_pickable(&layers), expected["pickable"], "{}", object.id);
        assert_eq!(shown.styling.color.as_deref(), expected["color"].as_str(), "{}", object.id);
        assert_eq!(shown.styling.material.as_deref(), expected["material"].as_str(), "{}", object.id);
    }
}

#[test]
fn the_committed_layer_vectors_are_what_the_mutations_produce() {
    let vectors = [
        "➕create-layer/🌱️inserts",
        "🗑️delete-layer/🚫️removes",
        "🏷️rename-layer/🔤️renames",
        "🔀️reorder-layer/🔝️raises",
        "👁️change-layer-hidden/🙈️hides",
        "🔒change-layer-locked/🔒️locks",
        "🎨️change-layer-color/🎨️paints",
        "🧱️change-layer-material/🧱️assigns",
    ];
    let root = semio_framework_test_fixtures::fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations");
    for vector in vectors {
        let read = |leaf: &str| std::fs::read_to_string(root.join(vector).join(leaf)).unwrap_or_else(|error| panic!("{vector}/{leaf}: {error}"));
        let snapshot = |leaf: &str| -> CadSnapshot { semio_framework_pack_json::from_json_str(&read(leaf), semio_framework_pack_json::JsonMemberPolicy::Reject).expect(vector) };
        let before = snapshot("📸️snapshot/⬅️before/🔣️.json");
        let mutation: CadMutation = semio_framework_pack_json::from_json_str(&read("🦠️mutation/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect(vector);
        let outcome = mutation.diff(&before);
        let produced: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(outcome.diff())).expect(vector);
        assert_eq!(produced, serde_json::from_str::<serde_json::Value>(&read("🔺️diff/🔣️.json")).expect(vector), "{vector}");
        let after = applied(&before, &mutation);
        assert_eq!(after, snapshot("📸️snapshot/➡️after/🔣️.json"), "{vector}");
        let restored = mutation.inverse(&before).expect(vector).iter().fold(after, |current, step| applied(&current, step));
        assert_eq!(restored, before, "{vector}");
    }
}
