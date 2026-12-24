use super::{entries, PROGRAM_DIALECT};
use crate::standards::v1::subsets::any::schema::snapshot::{sample_plugin, ProgramSnapshot};
use semio_framework::io_schema::{IoEntryDescriptor, IoPayload};
use semio_framework_artifact_reference::{ArtifactDialect, Dialect};
use semio_framework_test_fixtures::fixture_text;
use semio_framework_test_original_snapshot_owners::io_run;
use semio_os_kernel::io::io_mechanism::{io_entries, io_register, io_route};
use semio_os_kernel::sqlite_snapshot::SqliteDatabaseLimits;
use semio_s_artifact_stdio_semio_document_snapshot::schema::snapshot::SemioDocumentSnapshot;
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::SemioGraphSnapshot;
use semio_s_artifact_stdio_semio_model_snapshot::schema::snapshot::SemioModelSnapshot;
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableCellKind, SemioTableColumn, SemioTableRow, SemioTableSnapshot};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;

async fn run(from: Dialect, into: Dialect, payload: IoPayload) -> Result<(IoPayload, Vec<String>), String> {
    io_register(entries()).expect("program io registration");
    let route = io_route(&ArtifactDialect::from(from), &ArtifactDialect::from(into), 1).await.expect("registered edge").value;
    let outcome = io_run(&route, payload, SqliteDatabaseLimits::default(), &mut |_| true).await.map_err(|error| format!("{error:?}"))?;
    Ok((outcome.value, outcome.diagnostics.iter().map(|diagnostic| format!("{}: {}", diagnostic.code.0, diagnostic.message)).collect()))
}

fn packed<T: pack::snapshot::ArtifactPack>(value: &T) -> IoPayload {
    IoPayload::Binary(value.encode_pack())
}

fn unpacked<T: pack::snapshot::ArtifactPack>(payload: &IoPayload) -> T {
    let IoPayload::Binary(bytes) = payload else { panic!("binary payload") };
    T::decode_pack(bytes).expect("snapshot pack")
}

async fn export<T: pack::snapshot::ArtifactPack>(program: &ProgramSnapshot, into: Dialect) -> (T, Vec<String>) {
    let (payload, diagnostics) = run(PROGRAM_DIALECT, into, packed(program)).await.expect("export");
    (unpacked(&payload), diagnostics)
}

async fn import<T: pack::snapshot::ArtifactPack>(value: &T, from: Dialect) -> ProgramSnapshot {
    unpacked(&run(from, PROGRAM_DIALECT, packed(value)).await.expect("import").0)
}

fn has(diagnostics: &[String], code: &str) -> bool {
    diagnostics.iter().any(|diagnostic| diagnostic.starts_with(code))
}

fn dialect(subset: &'static str) -> Dialect {
    super::hub_dialect(subset)
}

#[semio_framework_async_macros::async_test]
async fn registered_edges_match_the_neutral_descriptors() {
    io_register(entries()).expect("program io registration");
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/📇️descriptor-parity.json")).expect("fixture");
    let mut expected = semio_framework_pack_json::from_json_str::<Vec<IoEntryDescriptor>>(&fixture["entries"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("descriptors");
    let mut registered = io_entries().into_iter().filter(|entry| entry.from.artifact_kind == "s.architect.program" || entry.into.artifact_kind == "s.architect.program").filter(|entry| !entry.from.artifact_kind.contains("sqlite") && !entry.into.artifact_kind.contains("sqlite")).collect::<Vec<_>>();
    registered.sort_by_key(|entry| format!("{entry:?}"));
    expected.sort_by_key(|entry| format!("{entry:?}"));
    assert_eq!(registered, expected);
}

#[semio_framework_async_macros::async_test]
async fn room_schedule_round_trips_names_areas_and_units() {
    let mut program = sample_plugin();
    program.elements[0].area.min = Some(0.1 + 0.2);
    program.elements[1].area.unit = "ft2".into();
    let (table, diagnostics) = export::<SemioTableSnapshot>(&program, dialect("table")).await;
    assert_eq!(table.rows.len(), 2);
    assert!(has(&diagnostics, "architect.program.table.part-dropped: stakeholders"));
    assert!(has(&diagnostics, "architect.program.table.part-dropped: adjacencies"));
    let restored = import(&table, dialect("table")).await;
    for (before, after) in program.elements.iter().zip(&restored.elements) {
        assert_eq!((&after.header.id, &after.header.name, &after.code, &after.kind, &after.level), (&before.header.id, &before.header.name, &before.code, &before.kind, &before.level));
        assert_eq!((&after.area, &after.occupancy, &after.volume, &after.height), (&before.area, &before.occupancy, &before.volume, &before.height));
    }
    assert_eq!(restored.elements[0].area.min.map(f64::to_bits), Some((0.1_f64 + 0.2).to_bits()));
}

#[semio_framework_async_macros::async_test]
async fn a_foreign_room_schedule_imports_only_what_it_states() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🔣️room-schedule.json")).expect("fixture");
    let table = |columns: &serde_json::Value, rows: Vec<&serde_json::Value>| SemioTableSnapshot {
        columns: columns.as_array().expect("columns").iter().map(|name| SemioTableColumn { name: name.as_str().expect("name").into(), kind: SemioTableCellKind::Str }).collect(),
        rows: rows.into_iter().map(|row| SemioTableRow { cells: row.as_array().expect("row").iter().map(|cell| cell.as_str().map_or(SemioValue::Null, |value| SemioValue::Str { value: value.into() })).collect() }).collect(),
        ..SemioTableSnapshot::default()
    };
    let (payload, diagnostics) = run(dialect("table"), PROGRAM_DIALECT, packed(&table(&fixture["columns"], fixture["rows"].as_array().expect("rows").iter().collect()))).await.expect("import");
    let program: ProgramSnapshot = unpacked(&payload);
    let expected = &fixture["expected"];
    let actual = serde_json::json!({
        "names": program.elements.iter().map(|element| element.header.name.clone()).collect::<Vec<_>>(),
        "kinds": program.elements.iter().map(|element| super::word(&element.kind)).collect::<Vec<_>>(),
        "areaMin": program.elements.iter().map(|element| element.area.min).collect::<Vec<_>>(),
        "areaTarget": program.elements.iter().map(|element| element.area.target).collect::<Vec<_>>(),
        "areaUnit": program.elements.iter().map(|element| element.area.unit.clone()).collect::<Vec<_>>(),
    });
    for key in ["names", "kinds", "areaMin", "areaTarget", "areaUnit"] {
        assert_eq!(actual[key], expected[key], "{key}");
    }
    for code in expected["diagnostics"].as_array().expect("diagnostics") {
        assert!(has(&diagnostics, code.as_str().expect("code")), "{code} in {diagnostics:?}");
    }
    for refused in fixture["refused"].as_array().expect("refused") {
        assert!(run(dialect("table"), PROGRAM_DIALECT, packed(&table(&refused["columns"], vec![&refused["row"]]))).await.is_err(), "{refused}");
    }
}

#[semio_framework_async_macros::async_test]
async fn adjacency_graph_round_trips_rooms_and_edges() {
    let program = sample_plugin();
    let (graph, diagnostics) = export::<SemioGraphSnapshot>(&program, dialect("graph")).await;
    assert_eq!((graph.nodes.len(), graph.edges.len()), (2, 1));
    assert!(has(&diagnostics, "architect.program.graph.element-fields-dropped"));
    let restored = import(&graph, dialect("graph")).await;
    for (before, after) in program.elements.iter().zip(&restored.elements) {
        assert_eq!((&after.header.id, &after.header.name, &after.code, &after.kind, &after.level), (&before.header.id, &before.header.name, &before.code, &before.kind, &before.level));
    }
    let (before, after) = (&program.adjacencies[0], &restored.adjacencies[0]);
    assert_eq!((&after.header.id, &after.header.name, &after.element_a_id, &after.element_b_id), (&before.header.id, &before.header.name, &before.element_a_id, &before.element_b_id));
    assert_eq!((&after.kind, &after.connection, after.weight, after.shared_wall, after.shared_entry), (&before.kind, &before.connection, before.weight, before.shared_wall, before.shared_entry));
}

#[semio_framework_async_macros::async_test]
async fn spatial_tree_round_trips_places_and_names_skipped_elements() {
    use crate::standards::v1::subsets::any::schema::registers::ProgramElementKind;
    let mut program = sample_plugin();
    let mut building = super::blank_element("building-1", "Clinic", ProgramElementKind::Building);
    let mut zone = super::blank_element("zone-1", "Public", ProgramElementKind::Zone);
    zone.parent_id = Some(building.header.id.clone());
    program.elements[0].parent_id = Some(zone.header.id.clone());
    building.parent_id = None;
    program.elements.extend([building, zone]);
    let (model, diagnostics) = export::<SemioModelSnapshot>(&program, dialect("model")).await;
    assert_eq!(model.spatial.len(), 3);
    assert!(model.elements.is_empty());
    assert!(has(&diagnostics, "architect.program.model.element-not-spatial: element zone-1"));
    assert!(has(&diagnostics, "architect.program.model.element-fields-dropped"));
    let restored = import(&model, dialect("model")).await;
    assert_eq!(restored.elements.iter().map(|element| element.header.name.as_str()).collect::<Vec<_>>(), ["Reception", "Waiting", "Clinic"]);
    assert_eq!(restored.elements[0].parent_id.as_ref().map(|id| id.0.as_str()), Some("building-1"));
}

#[semio_framework_async_macros::async_test]
async fn programme_brief_names_every_room_and_adjacency() {
    let program = sample_plugin();
    let (document, diagnostics) = export::<SemioDocumentSnapshot>(&program, dialect("document")).await;
    let text = format!("{:?}", document.blocks);
    for expected in ["Sample Clinic", "Reception", "Waiting", "Reception ↔ Waiting", "Facilities Director", "target 25 m2"] {
        assert!(text.contains(expected), "{expected}");
    }
    assert!(has(&diagnostics, "architect.program.document.fields-dropped"));
}

#[semio_framework_async_macros::async_test]
async fn json_and_text_restore_the_exact_program() {
    let program = sample_plugin();
    for format in [super::JSON, super::TXT] {
        let (written, _) = run(PROGRAM_DIALECT, format, packed(&program)).await.expect("export");
        let IoPayload::Text(body) = &written else { panic!("text payload") };
        if format == super::JSON {
            let third_party: serde_json::Value = serde_json::from_str(body).expect("serde_json reads the export");
            assert_eq!(third_party["elements"][1]["header"]["name"], "Waiting");
            assert_eq!(third_party["elements"][1]["area"]["unit"], "m2");
        }
        let (restored, _) = run(format, PROGRAM_DIALECT, written).await.expect("import");
        assert_eq!(unpacked::<ProgramSnapshot>(&restored), program, "{}", format.artifact_kind);
    }
}

#[semio_framework_async_macros::async_test]
async fn delimited_register_rows_read_with_an_independent_reader() {
    let program = sample_plugin();
    for (format, delimiter) in [(super::CSV, b','), (super::TSV, b'\t')] {
        let (written, diagnostics) = run(PROGRAM_DIALECT, format, packed(&program)).await.expect("export");
        let IoPayload::Text(body) = &written else { panic!("text payload") };
        let names = csv::ReaderBuilder::new().delimiter(delimiter).from_reader(body.as_bytes()).records().map(|record| record.expect("record")[2].to_string()).collect::<Vec<_>>();
        assert!(names.contains(&"Waiting".to_string()), "{names:?}");
        assert!(!diagnostics.is_empty());
    }
}
