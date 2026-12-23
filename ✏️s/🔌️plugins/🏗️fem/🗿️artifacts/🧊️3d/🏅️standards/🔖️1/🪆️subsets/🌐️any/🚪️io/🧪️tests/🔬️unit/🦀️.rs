use crate::standards::v1::subsets::any::io::export::serializers::artifacts::csv::v_rfc4180::any::csv_text;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::json_text;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::obj::v3_0::any::obj_text;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::stl::v_ascii::any::stl_text;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::dsl_text;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotRetiring;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::from_json_text;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::from_dsl_text as parse_dsl_text;

fn from_dsl_text(text: &str) -> Result<Fem3dSnapshotRetiring, semio_framework::io_schema::IoError> {
    parse_dsl_text(text).map(Fem3dSnapshotRetiring::new)
}

/// 📄️ This subset's handcrafted `.semio` DSL example asset — the same bytes the shipped example
/// serves to the shell.
const EXAMPLE: &str = crate::examples::demo::PRIMARY_TEXT;

#[semio_framework_async_macros::async_test]
async fn txt_round_trips_the_example() {
    let snapshot = from_dsl_text(EXAMPLE).expect("the shipped example must parse");
    let printed = dsl_text(&snapshot);
    assert_eq!(*from_dsl_text(&printed).unwrap(), *snapshot, "txt is not a fixed point");
}

#[semio_framework_async_macros::async_test]
async fn json_round_trips_the_example() {
    let snapshot = from_dsl_text(EXAMPLE).expect("the shipped example must parse");
    assert_eq!(*Fem3dSnapshotRetiring::new(from_json_text(&json_text(&snapshot)).expect("json must read back")), *snapshot, "json is not a lossless round trip");
}

/// 🔮️ The third-party `csv` reader (test-only) reads the node table back coordinate for coordinate.
#[semio_framework_async_macros::async_test]
async fn csv_is_the_node_table_read_by_a_third_party_reader() {
    let snapshot = from_dsl_text(EXAMPLE).expect("the shipped example must parse");
    let text = csv_text(&snapshot);
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    assert_eq!(reader.headers().expect("header").iter().collect::<Vec<_>>(), ["id", "x", "y", "z"]);
    let rows: Vec<csv::StringRecord> = reader.records().map(|row| row.expect("row")).collect();
    assert_eq!(rows.len(), snapshot.nodes.len());
    for (row, node) in rows.iter().zip(snapshot.nodes.iter()) {
        assert_eq!(&row[0], node.id.as_str());
        let read: Vec<f64> = row.iter().skip(1).map(|value| value.parse().expect("number")).collect();
        assert_eq!(read, [node.x, node.y, node.z].to_vec(), "coordinates survive bit for bit");
    }
}

#[semio_framework_async_macros::async_test]
async fn geometry_exports_are_real() {
    let snapshot = from_dsl_text(EXAMPLE).expect("the shipped example must parse");
    assert!(stl_text(&snapshot).expect("stl export must succeed").starts_with("solid"), "stl export must be real ascii stl");
    obj_text(&snapshot).expect("obj export must succeed");
}

#[semio_framework_async_macros::async_test]
async fn io_declaration_registers_every_declared_hop() {
    let declaration = super::io();
    assert_eq!(declaration.entries.len(), 17, "one row per foreign format and direction");
    let own = "s.fem.fem3d";
    let mut foreign: Vec<&str> = Vec::new();
    for entry in declaration.entries {
        assert!(entry.from.artifact_kind == own || entry.into.artifact_kind == own, "every entry must touch this subset's own dialect");
        foreign.push(if entry.from.artifact_kind == own { entry.into.artifact_kind } else { entry.from.artifact_kind });
    }
    foreign.sort_unstable();
    foreign.dedup();
    assert_eq!(foreign, vec!["framework.io.text", "s.stdio.csv", "s.stdio.dwg", "s.stdio.dxf", "s.stdio.gltf", "s.stdio.json", "s.stdio.obj", "s.stdio.ply", "s.stdio.png", "s.stdio.stl", "s.stdio.xlsx"]);
}

#[test]
fn computation_artifact_kind_matches_computation_fem3d() {
    let kind = crate::standards::v1::subsets::any::io::computation_artifact_kind();
    assert_eq!(kind.id, "computation.fem3d");
    assert_eq!(kind.component_kind, "fem3d-results");
    assert_eq!(kind.schema, "computation.fem3d");
}
