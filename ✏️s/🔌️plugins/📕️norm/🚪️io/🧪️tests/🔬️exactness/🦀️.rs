//! 🧪️ Exact Norm value-hub conversion against the authored EN 1990 snapshot.

use semio_s_artifact_norm_en1990_model::En1990Snapshot;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};
use semio_s_plugin_norm_io::value;

fn example() -> En1990Snapshot {
    serde_json::from_str(include_str!("../../../🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json")).expect("authored EN 1990 showcase")
}

#[test]
fn authored_snapshot_round_trips_without_changing_serde_json() {
    let source = example();
    let graph = value::export(&source).expect("export the complete value graph");
    let restored: En1990Snapshot = value::import(&graph).expect("reimport the exact value graph");
    assert_eq!(restored, source);
    assert_eq!(serde_json::to_value(&restored).unwrap(), serde_json::to_value(&source).unwrap());
}

#[test]
fn repeated_and_unknown_inputs_are_refused() {
    let source = example();
    let mut repeated = value::export(&source).unwrap();
    let SemioValue::Map { entries } = &mut repeated.root else { panic!("snapshot must export as a map") };
    let key = entries.first().expect("snapshot has members").key.clone();
    entries.push(SemioValueEntry { key, value: SemioValue::Bool { value: true } });
    assert!(value::import::<En1990Snapshot>(&repeated).is_err());

    let mut unknown = value::export(&source).unwrap();
    let SemioValue::Map { entries } = &mut unknown.root else { panic!("snapshot must export as a map") };
    entries.push(SemioValueEntry { key: "__unrecognised_norm_input__".into(), value: SemioValue::Bool { value: true } });
    assert!(value::import::<En1990Snapshot>(&unknown).is_err());
}
