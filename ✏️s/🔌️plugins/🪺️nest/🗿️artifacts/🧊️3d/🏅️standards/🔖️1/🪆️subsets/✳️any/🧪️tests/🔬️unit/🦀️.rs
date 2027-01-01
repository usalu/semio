//! 🧪️ Laws over the language-neutral fixtures: apply, exact inverse, every codec, and two third-party oracles.

use crate::io::{binary, text};
use crate::schema::diff::Nest3dDiff;
use crate::schema::mutations::{Nest3dMutation, KINDS};
use crate::schema::snapshot::*;
use pack::snapshot::{ArtifactPack, ArtifactSqliteSnapshot};
use protocol::{ColdDiffAlgebra, ColdMutation, ColdMutationDiff, Mutation, OpBinary, OpText};
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};
use semio_os_kernel::sqlite_snapshot::{export_sqlite_database, import_sqlite_database, SqliteDatabaseLimits, SqliteSnapshotControl};
use semio_os_kernel::{DiffBinary, DiffText};
use std::io::Write;
use std::process::{Command, Stdio};

const FIXTURES: &str = include_str!("../🧫️fixtures/🔣️.json");

struct Case {
    name: String,
    mutation: Nest3dMutation,
    after: Nest3dSnapshot,
    rejected: bool,
}

fn parsed<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{value}: {error:?}"))
}

fn fixtures() -> (Nest3dSnapshot, Vec<Case>) {
    let document: serde_json::Value = serde_json::from_str(FIXTURES).unwrap();
    let cases = document["cases"].as_array().unwrap().iter().map(|case| Case { name: case["name"].as_str().unwrap().to_string(), mutation: parsed(&case["mutation"]), after: parsed(&case["after"]), rejected: case["rejected"].as_bool().unwrap_or(false) }).collect();
    (parsed(&document["base"]), cases)
}

fn applied(base: &Nest3dSnapshot, mutation: &Nest3dMutation) -> Nest3dSnapshot {
    let outcome = mutation.diff(base);
    semio_os_kernel::apply_diff_cold(outcome.diff(), base).expect("the delta applies")
}

#[test]
fn fixtures_are_valid_and_cover_every_kind() {
    let (base, cases) = fixtures();
    base.validate().unwrap();
    let covered: std::collections::BTreeSet<_> = cases.iter().map(|case| case.mutation.descriptor().semantic_kind).collect();
    assert_eq!(covered, KINDS.iter().copied().collect());
    cases.iter().for_each(|case| case.after.validate().unwrap_or_else(|error| panic!("{}: {error}", case.name)));
}

#[test]
fn every_case_applies_and_its_inverse_restores_the_base_exactly() {
    let (base, cases) = fixtures();
    for case in cases {
        let next = applied(&base, &case.mutation);
        assert_eq!(next, case.after, "{}", case.name);
        let worst = case.mutation.diff(&base).messages().iter().map(|message| message.level).max();
        assert_eq!(worst >= Some(semio_framework_diagnostic::Severity::Error), case.rejected, "{}", case.name);
        if case.rejected {
            continue;
        }
        let mut undone = next;
        for back in case.mutation.inverse(&base).unwrap().into_iter().rev() {
            assert_eq!(back.descriptor().semantic_kind == "set-placements", case.mutation.descriptor().semantic_kind == "set-placements", "{}: only set-placements inverts to set-placements", case.name);
            undone = applied(&undone, &back);
        }
        assert_eq!(undone, base, "{}", case.name);
    }
}

#[test]
fn deltas_round_trip_and_invert() {
    let (base, cases) = fixtures();
    for case in cases {
        let diff = case.mutation.diff(&base).into_parts().0;
        assert_eq!(Nest3dDiff::parse_diff(&diff.print_diff()).unwrap(), diff, "{}", case.name);
        assert_eq!(Nest3dDiff::decode_diff(&diff.encode_diff().unwrap()).unwrap(), diff, "{}", case.name);
        assert_eq!(semio_os_kernel::apply_diff_cold(&diff.inverse(&base), &case.after).unwrap(), base, "{}", case.name);
        let mut summed = Nest3dDiff::default();
        summed.absorb(diff);
        assert_eq!(semio_os_kernel::apply_diff_cold(&summed, &base).unwrap(), case.after, "{}", case.name);
    }
}

#[test]
fn every_operation_round_trips_through_text_and_binary() {
    for case in fixtures().1 {
        let line = case.mutation.print_op();
        assert_eq!(Nest3dMutation::parse_op(&line).unwrap(), case.mutation, "{line}");
        assert_eq!(Nest3dMutation::decode_op(&case.mutation.encode_op().unwrap()).unwrap(), case.mutation, "{}", case.name);
        assert!(line.starts_with(case.mutation.descriptor().semantic_kind));
    }
}

fn documents() -> Vec<Nest3dSnapshot> {
    let (base, cases) = fixtures();
    let mut all = vec![Nest3dSnapshot::default(), base];
    all.extend(cases.into_iter().map(|case| case.after));
    all
}

#[test]
fn every_vector_has_the_committed_delta_and_outcome() {
    let root = subset().join("🧪️tests/🧫️fixtures/🧬️mutations");
    let mut checked = 0;
    for leaf in std::fs::read_dir(root).unwrap() {
        for scenario in std::fs::read_dir(leaf.unwrap().path()).unwrap() {
            let folder = scenario.unwrap().path();
            let read = |path: &str| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(folder.join(path).join("🔣️.json")).unwrap()).unwrap() };
            let json = |text: String| -> serde_json::Value { serde_json::from_str(&text).unwrap() };
            let before: Nest3dSnapshot = parsed(&read("📸️snapshot/⬅️before"));
            let mutation: Nest3dMutation = parsed(&read("🦠️mutation"));
            let outcome = mutation.diff(&before);
            let messages: Vec<_> = outcome.messages().iter().map(|message| serde_json::json!({ "level": json(to_json_string(&message.level)), "code": json(to_json_string(&message.code)) })).collect();
            let status = if protocol::DiffAlgebra::is_empty(outcome.diff()) { "rejected" } else { "applied" };
            let expected = read("🎯️outcome");
            assert_eq!(expected["status"], status, "{}", folder.display());
            assert_eq!(expected.get("messages").cloned().unwrap_or_else(|| serde_json::json!([])), serde_json::json!(messages), "{}", folder.display());
            assert_eq!(json(to_json_string(outcome.diff())), read("🔺️diff"), "{}", folder.display());
            assert_eq!(applied(&before, &mutation), parsed(&read("📸️snapshot/➡️after")), "{}", folder.display());
            checked += 1;
        }
    }
    assert!(checked >= fixtures().1.len());
}

#[test]
fn the_python_oracle_accepts_every_vector() {
    let report = run(python(), &[subset().join("🔮️oracles/🐍️.py").as_os_str(), "vectors".as_ref(), subset().join("🧪️tests/🧫️fixtures/🧬️mutations").as_os_str()], &[]);
    assert_eq!(report["failed"], serde_json::json!([]));
    assert!(report["checked"].as_u64().unwrap() >= fixtures().1.len() as u64);
}

fn database_bytes(document: &Nest3dSnapshot) -> Vec<u8> {
    let mut progress = |_| true;
    let mut control = SqliteSnapshotControl::new(&mut progress, SqliteDatabaseLimits::default());
    let database = document.to_sqlite_database(&mut control).unwrap();
    export_sqlite_database(&database, SqliteDatabaseLimits::default(), &mut |_| true).unwrap()
}

#[test]
fn every_document_round_trips_through_text_pack_and_sqlite() {
    for document in documents() {
        assert_eq!(text::snapshot::parse_dsl(&text::snapshot::print_dsl(&document)).unwrap(), document);
        assert_eq!(binary::snapshot::decode(&binary::snapshot::encode(&document)).unwrap(), document);
        assert_eq!(Nest3dSnapshot::decode_pack(&document.encode_pack()).unwrap(), document);
        let database = import_sqlite_database(&database_bytes(&document), SqliteDatabaseLimits::default(), &mut |_| true).unwrap();
        let mut progress = |_| true;
        let mut control = SqliteSnapshotControl::new(&mut progress, SqliteDatabaseLimits::default());
        assert_eq!(Nest3dSnapshot::from_sqlite_database(&database, &mut control).unwrap(), document);
    }
}

#[test]
fn sqlite_reservation_identity_is_validated_at_both_boundaries() {
    use semio_os_kernel::sqlite_snapshot::SqliteValue;
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/sqlite-reservations.json")).unwrap();
    let mut document = documents().into_iter().find(|candidate| !candidate.parts.is_empty()).unwrap();
    document.placements.clear();
    document.parts[0].quantity = 2;
    let part_id = document.parts[0].id.clone();
    document.waiting_reservations = [0, 1].map(|copy| PlacementKey { part_id: part_id.clone(), copy }).into();
    let mut progress = |_| true;
    let mut control = SqliteSnapshotControl::new(&mut progress, SqliteDatabaseLimits::default());
    let reference = document.to_sqlite_database(&mut control).unwrap();
    for case in cases.as_array().unwrap() {
        let expected = case["accepted"].as_bool().unwrap();
        let mut next = document.clone();
        let mut database = reference.clone();
        let table = database.tables.iter_mut().find(|table| table.name == "nest3d_waiting_reservation").unwrap();
        for (index, copy) in case["copies"].as_array().unwrap().iter().enumerate() {
            let copy = u32::try_from(copy.as_u64().unwrap()).unwrap();
            next.waiting_reservations[index].copy = copy;
            table.rows[index].values[4] = SqliteValue::Integer(copy.into());
        }
        assert_eq!(next.to_sqlite_database(&mut control).is_ok(), expected, "{case}");
        assert_eq!(Nest3dSnapshot::from_sqlite_database(&database, &mut control).is_ok(), expected, "{case}");
    }
}

#[test]
fn the_sqlite_host_bounds_and_validates_every_document() {
    use semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot;
    let codec = Nest3dSnapshot::sqlite_snapshot_codec().unwrap();
    assert_eq!(codec.schema.as_ref(), Nest3dSnapshot::SQLITE_SCHEMA);
    assert_eq!(codec.snapshot_type, Some(std::any::TypeId::of::<Nest3dSnapshot>()));
    use semio_os_kernel::os_store::serialization::ArtifactSqliteSnapshotHost;
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.nest.nest3d".into(), standard: "1".into(), subset: "*".into() };
    for document in documents() {
        let mut progress = |_| true;
        let mut control = SqliteSnapshotControl::new(&mut progress, SqliteDatabaseLimits::default());
        document.preflight_sqlite_snapshot_encoding(semio_os_kernel::sqlite_snapshot::SnapshotEncoding::Text, &mut control).unwrap();
        let database = document.to_sqlite_database(&mut control).unwrap();
        assert!(document.validate_sqlite_snapshot_subset(&dialect, &database, &mut control).is_ok());
        let foreign = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.nest.nest2d".into(), ..dialect.clone() };
        assert!(document.validate_sqlite_snapshot_subset(&foreign, &database, &mut control).is_err());
    }
}

#[test]
fn foreign_text_and_bytes_are_refused() {
    assert!(text::snapshot::parse_dsl("nonsense {}").is_err());
    assert!(binary::snapshot::decode(b"nonsense").is_err());
    assert!(Nest3dMutation::parse_op("fold-part {}").is_err());
}

fn run(program: &str, arguments: &[&std::ffi::OsStr], input: &[u8]) -> serde_json::Value {
    let mut child = Command::new(program).args(arguments).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap_or_else(|error| panic!("{program}: {error}"));
    child.stdin.take().unwrap().write_all(input).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{program} failed");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn subset() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

fn python() -> &'static str {
    if cfg!(windows) {
        "python"
    } else {
        "python3"
    }
}

#[test]
fn the_python_oracle_computes_the_same_documents() {
    let report = run(python(), &[subset().join("🔮️oracles/🐍️.py").as_os_str(), "mutations".as_ref(), subset().join("🧪️tests/🧫️fixtures/🔣️.json").as_os_str()], &[]);
    assert_eq!(report["failed"], serde_json::json!([]));
    assert!(report["checked"].as_u64().unwrap() >= fixtures().1.len() as u64);
}

#[test]
fn the_third_party_sqlite_reader_sees_the_same_rows() {
    let document = fixtures().0;
    let report = run(python(), &[subset().join("🔮️oracles/🐍️.py").as_os_str(), "sqlite".as_ref()], &database_bytes(&document));
    assert_eq!(report["integrity"], "ok");
    assert_eq!(report["parts"], serde_json::json!(document.parts.iter().map(|part| (part.id.clone(), part.quantity)).collect::<Vec<_>>()));
    assert_eq!(report["containers"], serde_json::json!(document.containers.iter().map(|row| (row.id.clone(), row.quantity)).collect::<Vec<_>>()));
    let expected: Vec<_> = document.placements.iter().map(|row| serde_json::json!([row.part_id, row.copy, row.container_id, row.container_copy, row.pose.x, row.pose.y, row.pose.z, u8::from(row.pinned)])).collect();
    assert_eq!(report["placements"], serde_json::json!(expected));
}

#[test]
fn the_third_party_schema_validator_accepts_fixtures_and_payloads() {
    let root = subset().canonicalize().unwrap().ancestors().find(|folder| folder.join("node_modules/ajv").is_dir()).expect("ajv is installed in the repository").to_path_buf();
    let report = run("node", &[subset().join("🔮️oracles/🟨️.cjs").as_os_str(), root.as_os_str()], &[]);
    assert_eq!(report["failed"], serde_json::json!([]));
}

fn grid(triangles: usize) -> Part3d {
    let side = (triangles as f64 / 2.0).sqrt().ceil() as usize;
    let mut positions = Vec::new();
    for y in 0..=side {
        for x in 0..=side {
            positions.extend([x as f64 * 1.37, y as f64 * 1.91, ((x * y) % 7) as f64 * 0.43]);
        }
    }
    let mut indices = Vec::new();
    for y in 0..side {
        for x in 0..side {
            let corner = (y * (side + 1) + x) as u32;
            let above = corner + side as u32 + 1;
            indices.extend([corner, corner + 1, above, corner + 1, above + 1, above]);
        }
    }
    Part3d { id: "mesh".into(), shape: Shape3d::Mesh { positions, indices }, quantity: 1, ..Default::default() }
}

#[test]
fn an_inline_mesh_part_fits_one_operation_up_to_the_measured_size() {
    let ceiling: usize = 262_144 - 4_096;
    for triangles in [1_000, 5_000, 10_000, 20_000, 40_000] {
        let part = grid(triangles);
        let Shape3d::Mesh { positions, indices } = &part.shape else { unreachable!() };
        let (vertices, faces) = (positions.len() / 3, indices.len() / 3);
        let bytes = Nest3dMutation::CreatePart(crate::schema::mutations::create_part::CreatePart { part, placements: Vec::new(), reservations: Vec::new(), counterpart_sources: Vec::new() }).encode_op().unwrap().len();
        println!("inline mesh: {faces} triangles, {vertices} vertices, {bytes} bytes, ceiling {ceiling}");
        assert_eq!(bytes <= ceiling, triangles <= 20_000, "{faces} triangles take {bytes} bytes");
    }
}

#[test]
fn every_leaf_publishes_compiled_inputs() {
    let compiled = <Nest3dMutation as Mutation<Nest3dSnapshot>>::COMPILED_INPUTS;
    assert_eq!(compiled.len(), KINDS.len());
    for inputs in compiled {
        let inputs = inputs.expect("compiled inputs");
        assert!(inputs.definitions_json.is_ok(), "{}: {:?}", inputs.semantic_kind, inputs.definitions_json);
    }
}

#[test]
fn waiting_placement_and_undo_refuse_concurrent_changes() {
    let (base, cases) = fixtures();
    let forward = &cases.iter().find(|case| case.name == "change-placement-waiting").unwrap().mutation;
    let placed = applied(&base, forward);
    let inverse = forward.inverse(&base).unwrap().pop().unwrap();
    assert_eq!(applied(&placed, &inverse), base);
    let mut concurrent = placed.clone();
    concurrent.placements.iter_mut().find(|row| row.part_id == "a" && row.copy == 1).unwrap().pose.x += 1.0;
    assert_eq!(applied(&concurrent, forward), concurrent);
    assert_eq!(applied(&concurrent, &inverse), concurrent);
    assert!(forward.inverse(&concurrent).unwrap().is_empty());
}

#[test]
fn mesh_scale_has_compact_exact_inverse_and_delta_algebra() {
    use crate::schema::mutations::scale_mesh_container::ScaleMeshContainer;
    let positions = vec![1.0,2.0,3.0,5.0,2.0,3.0,1.0,8.0,3.0,1.0,2.0,11.0];
    let indices = vec![0,2,1,0,1,3,0,3,2,1,2,3];
    let source_id = mesh_source_id(&positions, &indices);
    let mut base = Nest3dSnapshot::default();
    base.containers.push(Container3d { id: "mesh".into(), shape: ContainerShape3d::Mesh { positions, indices, source_id: source_id.clone(), scale: [1.0; 3] }, ..Container3d::default() });
    let operation = Nest3dMutation::ScaleMeshContainer(ScaleMeshContainer { id: "mesh".into(), expected_source_id: source_id.clone(), expected_scale: [1.0; 3], scale: [2.0,0.5,3.0] });
    let delta = operation.diff(&base).into_parts().0;
    assert!(to_json_string(&delta).len() < 500);
    assert!(delta.containers.modified[0].patch.row.is_none());
    let next = semio_os_kernel::apply_diff_cold(&delta, &base).unwrap();
    let back = operation.inverse(&base).unwrap().pop().unwrap();
    assert_eq!(applied(&next, &back), base);
    assert_eq!(semio_os_kernel::apply_diff_cold(&delta.inverse(&base), &next).unwrap(), base);
    let redo = back.inverse(&next).unwrap().pop().unwrap();
    assert_eq!(applied(&base, &redo), next);
    assert!(protocol::DiffAlgebra::is_empty(operation.diff(&next).diff()));
    let second = Nest3dMutation::ScaleMeshContainer(ScaleMeshContainer { id: "mesh".into(), expected_source_id: source_id, expected_scale: [2.0,0.5,3.0], scale: [3.0,0.5,3.0] });
    let final_document = applied(&next, &second);
    let mut combined = delta;
    combined.absorb(second.diff(&next).into_parts().0);
    assert_eq!(semio_os_kernel::apply_diff_cold(&combined, &base).unwrap(), final_document);
    assert_eq!(semio_os_kernel::apply_diff_cold(&combined.inverse(&base), &final_document).unwrap(), base);
}

#[test]
fn resize_container_refuses_mesh_and_cross_kind_replacements() {
    use crate::schema::mutations::resize_container::ResizeContainer;
    let positions = vec![1.0,2.0,3.0,5.0,2.0,3.0,1.0,8.0,3.0,1.0,2.0,11.0];
    let indices = vec![0,2,1,0,1,3,0,3,2,1,2,3];
    let source_id = mesh_source_id(&positions, &indices);
    let shape = ContainerShape3d::Mesh { positions, indices, source_id, scale: [1.0; 3] };
    let mut base = Nest3dSnapshot::default();
    base.containers.push(Container3d { id: "mesh".into(), shape: shape.clone(), ..Container3d::default() });
    let op = Nest3dMutation::ResizeContainer(ResizeContainer { id: "mesh".into(), expected: shape.clone(), shape });
    assert!(protocol::DiffAlgebra::is_empty(op.diff(&base).diff()));
    assert!(op.inverse(&base).unwrap().is_empty());
    let box_shape = ContainerShape3d::Box { width: 10.0, depth: 10.0, height: 10.0 };
    base.containers[0].shape = box_shape.clone();
    let op = Nest3dMutation::ResizeContainer(ResizeContainer { id: "mesh".into(), expected: box_shape, shape: ContainerShape3d::Cylinder { radius: 5.0, height: 10.0 } });
    assert!(protocol::DiffAlgebra::is_empty(op.diff(&base).diff()));
    assert!(op.inverse(&base).unwrap().is_empty());
}

#[test]
fn guarded_quantities_prune_restore_and_preserve_peer_edits() {
    use crate::schema::mutations::{set_part_quantity::SetPartQuantity, set_container_quantity::SetContainerQuantity};
    let (base, _) = fixtures();
    for (index, op) in [
        Nest3dMutation::SetPartQuantity(SetPartQuantity { restore_reservations: Vec::new(), expected_pruned_reservations: None, id: "a".into(), expected: 3, quantity: 1, restore: Vec::new(), expected_pruned: None }),
        Nest3dMutation::SetContainerQuantity(SetContainerQuantity { id: "c".into(), expected: 2, quantity: 1, restore: Vec::new(), expected_pruned: None }),
    ].into_iter().enumerate() {
        let diff = op.diff(&base).into_parts().0;
        assert_eq!(diff.placements.removed.len(), 1);
        assert!(to_json_string(&diff).len() < 800);
        let next = semio_os_kernel::apply_diff_cold(&diff, &base).unwrap();
        let mut undo = op.inverse(&base).unwrap();
        assert_eq!(undo.len(), 1);
        let inverse = undo.pop().unwrap();
        assert_eq!(applied(&next, &inverse), base);
        let mut peer = next.clone();
        let mut peer_row = base.placements.iter().find(|row| row.part_id == "a" && row.copy == 2).unwrap().clone();
        peer_row.pose.x += 7.0;
        if index == 0 { peer.parts.iter_mut().find(|part| part.id == "a").unwrap().quantity = 3; }
        else { peer_row.container_id = "d".into(); peer_row.container_copy = 0; }
        peer.placements.push(peer_row.clone());
        peer.canonicalize();
        assert!(protocol::DiffAlgebra::is_empty(inverse.diff(&peer).diff()));
        assert_eq!(applied(&peer, &inverse), peer);
        assert!(protocol::DiffAlgebra::is_empty(op.diff(&next).diff()));
    }
    let mut peer = base.clone();
    peer.parts.iter_mut().find(|part| part.id == "a").unwrap().label = Some("Peer edit".into());
    let op = Nest3dMutation::SetPartQuantity(SetPartQuantity { restore_reservations: Vec::new(), expected_pruned_reservations: None, id: "a".into(), expected: 3, quantity: 1, restore: Vec::new(), expected_pruned: None });
    assert_eq!(applied(&peer, &op).part("a").unwrap().label.as_deref(), Some("Peer edit"));
    let mesh_op = Nest3dMutation::SetPartQuantity(SetPartQuantity { restore_reservations: Vec::new(), expected_pruned_reservations: None, id: "b".into(), expected: 1, quantity: 2, restore: Vec::new(), expected_pruned: None });
    let diff = mesh_op.diff(&base).into_parts().0;
    assert!(diff.parts.modified[0].patch.row.is_none());
    assert!(to_json_string(&diff).len() < 500);
}

#[test]
fn quantity_rejects_an_inverse_that_exceeds_sync_admission() {
    use crate::schema::mutations::set_part_quantity::SetPartQuantity;
    let (mut base, _) = fixtures();
    let long_id = "c".repeat(300_000);
    base.containers.iter_mut().find(|container| container.id == "c").unwrap().id = long_id.clone();
    for row in &mut base.placements { if row.container_id == "c" { row.container_id = long_id.clone(); } }
    base.canonicalize();
    let op = Nest3dMutation::SetPartQuantity(SetPartQuantity { restore_reservations: Vec::new(), expected_pruned_reservations: None, id: "a".into(), expected: 3, quantity: 1, restore: Vec::new(), expected_pruned: None });
    let result = op.diff(&base);
    assert!(protocol::DiffAlgebra::is_empty(result.diff()));
    assert!(result.messages().iter().any(|message| message.level >= semio_framework_diagnostic::Severity::Error));
    assert!(op.inverse(&base).unwrap().is_empty());
}

#[test]
fn stale_record_patch_and_its_inverse_preserve_newer_quantity() {
    use crate::schema::mutations::{change_part::ChangePart, change_container::ChangeContainer, set_part_quantity::SetPartQuantity, set_container_quantity::SetContainerQuantity};
    let (base, _) = fixtures();
    let mut part = base.part("a").unwrap().clone();
    let crate::schema::snapshot::Shape3d::Box { width, .. } = &mut part.shape else { panic!("expected box") };
    *width += 1.0;
    let mut container = base.container("c").unwrap().clone();
    let crate::schema::snapshot::ContainerShape3d::Box { width, .. } = &mut container.shape else { panic!("expected box") };
    *width += 1.0;
    for (record, quantity) in [
        (Nest3dMutation::ChangePart(ChangePart { id: part.id, expected: base.part("a").unwrap().shape.clone(), shape: part.shape }), Nest3dMutation::SetPartQuantity(SetPartQuantity { restore_reservations: Vec::new(), expected_pruned_reservations: None, id: "a".into(), expected: 3, quantity: 4, restore: Vec::new(), expected_pruned: None })),
        (Nest3dMutation::ChangeContainer(ChangeContainer { id: container.id, expected: base.container("c").unwrap().shape.clone(), shape: container.shape }), Nest3dMutation::SetContainerQuantity(SetContainerQuantity { id: "c".into(), expected: 2, quantity: 3, restore: Vec::new(), expected_pruned: None })),
    ] {
        let record_diff = record.diff(&base).into_parts().0;
        let quantity_diff = quantity.diff(&base).into_parts().0;
        let head = semio_os_kernel::apply_diff_cold(&quantity_diff, &base).unwrap();
        let edited = semio_os_kernel::apply_diff_cold(&record_diff, &head).unwrap();
        assert_eq!(edited.part("a").unwrap().quantity, head.part("a").unwrap().quantity);
        assert_eq!(edited.container("c").unwrap().quantity, head.container("c").unwrap().quantity);
        let inverse = record.inverse(&base).unwrap().pop().unwrap();
        assert_eq!(applied(&edited, &inverse), head);
        let mut composed = quantity_diff;
        composed.absorb(record_diff);
        assert_eq!(semio_os_kernel::apply_diff_cold(&composed, &base).unwrap(), edited);
    }
}

#[test]
fn metadata_and_shape_patches_compose_in_both_orders() {
    use crate::schema::mutations::{change_part::ChangePart, set_part_metadata::SetPartMetadata};
    let (base, _) = fixtures();
    let original = base.part("a").unwrap();
    let expected = original.metadata(); let mut metadata = expected.clone(); metadata.material = Some("PETG".into());
    let metadata = Nest3dMutation::SetPartMetadata(SetPartMetadata { id: "a".into(), expected, metadata });
    let mut part = original.clone();
    let crate::schema::snapshot::Shape3d::Box { width, .. } = &mut part.shape else { panic!("expected box") }; *width += 1.0;
    let shape = Nest3dMutation::ChangePart(ChangePart { id: part.id, expected: original.shape.clone(), shape: part.shape });
    for (first, second) in [(&metadata, &shape), (&shape, &metadata)] {
        let first_diff = first.diff(&base).into_parts().0;
        let after_first = semio_os_kernel::apply_diff_cold(&first_diff, &base).unwrap();
        let second_diff = second.diff(&after_first).into_parts().0;
        let after = semio_os_kernel::apply_diff_cold(&second_diff, &after_first).unwrap();
        assert_eq!(after.part("a").unwrap().material.as_deref(), Some("PETG"));
        let mut composed = first_diff; composed.absorb(second_diff);
        assert_eq!(semio_os_kernel::apply_diff_cold(&composed, &base).unwrap(), after);
        assert_eq!(semio_os_kernel::apply_diff_cold(&composed.inverse(&base), &after).unwrap(), base);
    }
}

#[test]
fn container_metadata_composes_with_resize_scale_and_quantity() {
    use crate::schema::mutations::{resize_container::ResizeContainer, scale_mesh_container::ScaleMeshContainer, set_container_metadata::SetContainerMetadata, set_container_quantity::SetContainerQuantity};
    let (base, _) = fixtures(); let original = base.container("c").unwrap();
    let expected = original.metadata(); let mut metadata = expected.clone(); metadata.material = Some("steel".into());
    let metadata = Nest3dMutation::SetContainerMetadata(SetContainerMetadata { id: "c".into(), expected, metadata });
    let ContainerShape3d::Box { width, depth, height } = &original.shape else { panic!("expected box") };
    let resize = Nest3dMutation::ResizeContainer(ResizeContainer { id: "c".into(), expected: original.shape.clone(), shape: ContainerShape3d::Box { width: width + 1.0, depth: *depth, height: *height } });
    let quantity = Nest3dMutation::SetContainerQuantity(SetContainerQuantity { id: "c".into(), expected: original.quantity, quantity: original.quantity + 1, restore: Vec::new(), expected_pruned: None });
    for (first, second) in [(&metadata, &resize), (&resize, &metadata), (&metadata, &quantity), (&quantity, &metadata)] {
        let first_diff = first.diff(&base).into_parts().0; let after_first = semio_os_kernel::apply_diff_cold(&first_diff, &base).unwrap();
        let second_diff = second.diff(&after_first).into_parts().0; let after = semio_os_kernel::apply_diff_cold(&second_diff, &after_first).unwrap();
        assert_eq!(after.container("c").unwrap().material.as_deref(), Some("steel"));
        assert_eq!(after.container("c").unwrap().obstacles, original.obstacles);
        let mut composed = first_diff; composed.absorb(second_diff);
        assert_eq!(semio_os_kernel::apply_diff_cold(&composed, &base).unwrap(), after);
        assert_eq!(semio_os_kernel::apply_diff_cold(&composed.inverse(&base), &after).unwrap(), base);
    }
    let positions = vec![1.0,2.0,3.0,5.0,2.0,3.0,1.0,8.0,3.0,1.0,2.0,11.0]; let indices = vec![0,2,1,0,1,3,0,3,2,1,2,3]; let source_id = mesh_source_id(&positions, &indices);
    let mut mesh_base = Nest3dSnapshot::default(); mesh_base.containers.push(Container3d { id: "mesh".into(), shape: ContainerShape3d::Mesh { positions, indices, source_id: source_id.clone(), scale: [1.0; 3] }, ..Default::default() });
    let expected = mesh_base.containers[0].metadata(); let mut metadata = expected.clone(); metadata.material = Some("mesh material".into());
    let metadata = Nest3dMutation::SetContainerMetadata(SetContainerMetadata { id: "mesh".into(), expected, metadata });
    let scale = Nest3dMutation::ScaleMeshContainer(ScaleMeshContainer { id: "mesh".into(), expected_source_id: source_id, expected_scale: [1.0; 3], scale: [2.0, 1.0, 1.0] });
    for (first, second) in [(&metadata, &scale), (&scale, &metadata)] {
        let first_diff = first.diff(&mesh_base).into_parts().0; let after_first = semio_os_kernel::apply_diff_cold(&first_diff, &mesh_base).unwrap();
        let second_diff = second.diff(&after_first).into_parts().0; let after = semio_os_kernel::apply_diff_cold(&second_diff, &after_first).unwrap();
        assert_eq!(after.containers[0].material.as_deref(), Some("mesh material"));
        let mut composed = first_diff; composed.absorb(second_diff);
        assert_eq!(semio_os_kernel::apply_diff_cold(&composed, &mesh_base).unwrap(), after);
        assert_eq!(semio_os_kernel::apply_diff_cold(&composed.inverse(&mesh_base), &after).unwrap(), mesh_base);
    }
}

#[test]
fn waiting_reservations_are_guarded_atomic_and_restored() {
    use crate::schema::mutations::{change_copy_states::{ChangeCopyStates, CopyState3d, CopyStateChange}, change_placement::ChangePlacement, set_part_quantity::SetPartQuantity, delete_part::DeletePart};
    let (base, _) = fixtures(); let key = PlacementKey { part_id: "a".into(), copy: 1 };
    let reserve = Nest3dMutation::ChangeCopyStates(ChangeCopyStates { changes: vec![CopyStateChange { key: key.clone(), expected: CopyState3d::Waiting, replacement: CopyState3d::Reserved }], part_sources: None, container_sources: None, packing_source: None });
    let reserved = applied(&base, &reserve); assert!(reserved.is_waiting_reserved(&key)); reserved.validate().unwrap();
    let mut row = base.placements[0].clone(); row.copy = 1;
    let stale = Nest3dMutation::ChangePlacement(ChangePlacement { expected: None, replacement: Some(row.clone()) });
    assert!(protocol::DiffAlgebra::is_empty(stale.diff(&reserved).diff()));
    let place = Nest3dMutation::ChangeCopyStates(ChangeCopyStates { changes: vec![CopyStateChange { key: key.clone(), expected: CopyState3d::Reserved, replacement: CopyState3d::Placed { placement: row } }], part_sources: None, container_sources: None, packing_source: None });
    let placed = applied(&reserved, &place); assert!(!placed.is_waiting_reserved(&key)); placed.validate().unwrap();
    let undo = place.inverse(&reserved).unwrap().pop().unwrap(); assert_eq!(applied(&placed, &undo), reserved);
    let shrink = Nest3dMutation::SetPartQuantity(SetPartQuantity { id: "a".into(), expected: 3, quantity: 1, restore: Vec::new(), expected_pruned: None, restore_reservations: Vec::new(), expected_pruned_reservations: None });
    let reduced = applied(&reserved, &shrink); assert!(!reduced.is_waiting_reserved(&key));
    let undo = shrink.inverse(&reserved).unwrap().pop().unwrap(); assert_eq!(applied(&reduced, &undo), reserved);
    let delete = Nest3dMutation::DeletePart(DeletePart { id: "a".into(), expected: None, expected_placements: None, expected_reservations: None });
    let deleted = applied(&reserved, &delete); assert!(!deleted.is_waiting_reserved(&key));
    let undo = delete.inverse(&reserved).unwrap().pop().unwrap(); assert_eq!(applied(&deleted, &undo), reserved);
    let duplicate = Nest3dMutation::ChangeCopyStates(ChangeCopyStates { changes: vec![CopyStateChange { key: key.clone(), expected: CopyState3d::Reserved, replacement: CopyState3d::Waiting }, CopyStateChange { key, expected: CopyState3d::Reserved, replacement: CopyState3d::Waiting }], part_sources: None, container_sources: None, packing_source: None });
    assert!(protocol::DiffAlgebra::is_empty(duplicate.diff(&reserved).diff()));
}

#[test]
fn guarded_fill_rejects_changed_packing_inputs_and_undo_preserves_peer_edits() {
    use crate::schema::mutations::change_copy_states::{ChangeCopyStates, CopyState3d, CopyStateChange};
    let (mut base, _) = fixtures(); base.parts[0].quantity += 1;
    let report = run(python(), &[subset().join("🔮️oracles/🐍️.py").as_os_str(), "packing-source".as_ref()], to_json_string(&base).as_bytes());
    assert_eq!(report.as_str(), Some(packing_source(&base).as_str()));
    let mut row = base.placements[0].clone(); row.copy = 1;
    let fill = Nest3dMutation::ChangeCopyStates(ChangeCopyStates {
        changes: vec![CopyStateChange { key: row.placement_key(), expected: CopyState3d::Waiting, replacement: CopyState3d::Placed { placement: row } }],
        part_sources: None, container_sources: None, packing_source: Some(packing_source(&base)),
    });
    let mut peers = Vec::new();
    let mut peer = base.clone(); peer.placements[0].pose.x += 1.0; peers.push(peer);
    let mut peer = base.clone(); peer.parts[0].quantity += 1; peers.push(peer);
    let mut peer = base.clone(); peer.containers[0].quantity += 1; peers.push(peer);
    let mut peer = base.clone(); peer.rules.clearance += 1.0; peers.push(peer);
    let mut peer = base.clone(); peer.waiting_reservations.push(PlacementKey { part_id: "a".into(), copy: 3 }); peers.push(peer);
    for peer in peers { assert!(protocol::DiffAlgebra::is_empty(fill.diff(&peer).diff())); }
    let after = applied(&base, &fill);
    let undo = fill.inverse(&base).unwrap().pop().unwrap();
    let mut edited = after.clone(); edited.rules.clearance += 1.0;
    let mut expected = base.clone(); expected.rules.clearance += 1.0;
    assert_eq!(applied(&edited, &undo), expected);
}

#[test]
fn undoing_quantity_increases_refuses_newer_placements() {
    use crate::schema::mutations::{set_part_quantity::SetPartQuantity, set_container_quantity::SetContainerQuantity};
    let (base, _) = fixtures();
    let operations = [
        Nest3dMutation::SetPartQuantity(SetPartQuantity { restore_reservations: Vec::new(), expected_pruned_reservations: None, id: "a".into(), expected: 3, quantity: 4, restore: Vec::new(), expected_pruned: None }),
        Nest3dMutation::SetContainerQuantity(SetContainerQuantity { id: "c".into(), expected: 2, quantity: 3, restore: Vec::new(), expected_pruned: None }),
    ];
    for (i, op) in operations.into_iter().enumerate() {
        let mut head = applied(&base, &op);
        let reverse = op.inverse(&base).unwrap().pop().unwrap();
        let mut row = head.placements.iter().find(|row| row.part_id == "a" && row.copy == 2).unwrap().clone();
        if i == 0 { row.copy = 3; head.placements.push(row); } else { row.container_copy = 2; *head.placements.iter_mut().find(|item| item.part_id == "a" && item.copy == 2).unwrap() = row; }
        head.canonicalize();
        assert!(protocol::DiffAlgebra::is_empty(reverse.diff(&head).diff()));
        assert_eq!(applied(&head, &reverse), head);
        assert!(reverse.inverse(&head).unwrap().is_empty());
    }
}

#[test]
fn delete_and_restore_are_single_guarded_atomic_mutations() {
    use crate::schema::mutations::{delete_part::DeletePart, delete_container::DeleteContainer};
    let (base, _) = fixtures();
    for (index, delete) in [
        Nest3dMutation::DeletePart(DeletePart { expected_reservations: None, id: "a".into(), expected: None, expected_placements: None }),
        Nest3dMutation::DeleteContainer(DeleteContainer { id: "c".into(), expected: None, expected_placements: None }),
    ].into_iter().enumerate() {
        let deleted = applied(&base, &delete);
        let mut inverses = delete.inverse(&base).unwrap();
        assert_eq!(inverses.len(), 1);
        let restore = inverses.pop().unwrap();
        assert_eq!(applied(&deleted, &restore), base);
        let mut changed_counterpart = deleted.clone();
        if index == 0 {
            if let ContainerShape3d::Box { width, .. } = &mut changed_counterpart.containers.iter_mut().find(|row| row.id == "c").unwrap().shape { *width += 1.0; }
        } else {
            if let Shape3d::Box { width, .. } = &mut changed_counterpart.parts.iter_mut().find(|row| row.id == "a").unwrap().shape { *width += 1.0; }
        }
        assert!(protocol::DiffAlgebra::is_empty(restore.diff(&changed_counterpart).diff()));
        assert_eq!(applied(&changed_counterpart, &restore), changed_counterpart);
        let undo_restore = restore.inverse(&deleted).unwrap().pop().unwrap();
        let mut peer = base.clone();
        if index == 0 { peer.parts.iter_mut().find(|row| row.id == "a").unwrap().label = Some("Peer edit".into()); }
        else { peer.placements.iter_mut().find(|row| row.part_id == "a" && row.copy == 2).unwrap().pose.x += 1.0; }
        assert!(protocol::DiffAlgebra::is_empty(undo_restore.diff(&peer).diff()));
        assert_eq!(applied(&peer, &undo_restore), peer);
        assert!(undo_restore.inverse(&peer).unwrap().is_empty());
        if index == 1 {
            let mut conflict = deleted.clone();
            let mut row = base.placements.iter().find(|row| row.part_id == "a" && row.copy == 2).unwrap().clone();
            row.container_id = "d".into(); row.container_copy = 0;
            conflict.placements.push(row);
            conflict.canonicalize();
            assert!(protocol::DiffAlgebra::is_empty(restore.diff(&conflict).diff()));
            assert_eq!(applied(&conflict, &restore), conflict);
            assert!(conflict.container("c").is_none());
        }
    }
}

#[test]
fn delete_rejects_an_oversized_restoration_before_removing_the_owner() {
    use crate::schema::mutations::delete_part::DeletePart;
    let (mut base, _) = fixtures();
    base.parts.iter_mut().find(|row| row.id == "a").unwrap().label = Some("x".repeat(300_000));
    let delete = Nest3dMutation::DeletePart(DeletePart { expected_reservations: None, id: "a".into(), expected: None, expected_placements: None });
    let outcome = delete.diff(&base);
    assert!(protocol::DiffAlgebra::is_empty(outcome.diff()));
    assert!(outcome.messages().iter().any(|message| message.level >= semio_framework_diagnostic::Severity::Error));
    assert!(delete.inverse(&base).unwrap().is_empty());
}

#[test]
fn counterpart_sources_match_independent_fixture() {
    let (base, _) = fixtures();
    let expected: serde_json::Value = serde_json::from_str(include_str!("../../🧬️schema/📸️snapshot/🧫️counterpart-source.json")).unwrap();
    assert_eq!(inventory_row_source(base.part("a").unwrap()), expected["partA"].as_str().unwrap());
    assert_eq!(inventory_row_source(base.container("c").unwrap()), expected["containerC"].as_str().unwrap());
}

#[test]
fn a_stale_spatial_delta_cannot_place_a_reserved_copy_or_orphan_its_pin() {
    let (mut base, _) = fixtures();
    let row = base.placements.remove(0);
    let key = row.placement_key();
    let mut placed = base.clone();
    placed.placements.push(row);
    placed.canonicalize();
    let placement = Nest3dDiff::between(&base, &placed);
    let mut reserved = base.clone();
    reserved.waiting_reservations.push(key.clone());
    reserved.canonicalize();
    assert!(semio_os_kernel::apply_diff_cold(&placement, &reserved).is_err());
    let mut removed = base.clone();
    removed.parts.retain(|part| part.id != key.part_id);
    removed.placements.retain(|row| row.part_id != key.part_id);
    let deletion = Nest3dDiff::between(&base, &removed);
    assert!(semio_os_kernel::apply_diff_cold(&deletion, &reserved).is_err());
}

#[test]
fn guarded_obstacle_edits_compose_and_preserve_concurrent_target_changes() {
    use crate::schema::mutations::change_obstacle::ChangeObstacle;
    let (base, _) = fixtures();
    let original = base.container("c").unwrap().obstacles[0].clone();
    let second = Obstacle { id: "another".into(), x: 10.0, ..original.clone() };
    let change = |expected: Option<Obstacle>, replacement: Option<Obstacle>| {
        let obstacle_id = expected.as_ref().or(replacement.as_ref()).unwrap().id.clone();
        Nest3dMutation::ChangeObstacle(ChangeObstacle { container_id: "c".into(), obstacle_id, expected, replacement, before: None })
    };
    let add = change(None, Some(second.clone()));
    let edit = change(Some(original.clone()), Some(Obstacle { height: 45.0, ..original.clone() }));
    let remove = change(Some(original.clone()), None);

    let mut peer = base.clone();
    peer.containers[0].quantity += 1;
    peer.containers[0].label = Some("concurrent label".into());
    let first_delta = add.diff(&peer).into_parts().0;
    let after_add = semio_os_kernel::apply_diff_cold(&first_delta, &peer).unwrap();
    assert_eq!(after_add.container("c").unwrap().quantity, peer.containers[0].quantity);
    assert_eq!(after_add.container("c").unwrap().label, peer.containers[0].label);
    let after_edit = applied(&after_add, &edit);
    assert_eq!(after_edit.container("c").unwrap().obstacles[1], second);
    assert_eq!(after_edit.container("c").unwrap().obstacles[0].height, 45.0);
    assert!(protocol::DiffAlgebra::is_empty(remove.diff(&after_edit).diff()));
    let invalid = change(Some(original.clone()), Some(Obstacle { height: 0.0, ..original.clone() }));
    assert!(protocol::DiffAlgebra::is_empty(invalid.diff(&after_add).diff()));

    let second_delta = remove.diff(&after_add).into_parts().0;
    let after_remove = semio_os_kernel::apply_diff_cold(&second_delta, &after_add).unwrap();
    assert_eq!(after_remove.container("c").unwrap().obstacles, vec![second]);
    let restored = remove.inverse(&after_add).unwrap().iter().rev().fold(after_remove.clone(), |base, operation| applied(&base, operation));
    assert_eq!(restored, after_add);

    let mut composed = first_delta;
    composed.absorb(second_delta);
    assert_eq!(semio_os_kernel::apply_diff_cold(&composed, &peer).unwrap(), after_remove);
    assert_eq!(semio_os_kernel::apply_diff_cold(&composed.inverse(&peer), &after_remove).unwrap(), peer);
}

#[test]
fn obstacle_axis_edits_merge_and_undo_without_losing_peer_fields() {
    use crate::schema::mutations::change_obstacle::ChangeObstacle;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/obstacle-axis-concurrency.json")).unwrap();
    let original: Obstacle = parsed(&fixture["original"]);
    let (mut base, _) = fixtures();
    base.containers[0].obstacles = vec![original.clone()];
    let edit = |replacement: Obstacle| Nest3dMutation::ChangeObstacle(ChangeObstacle { container_id: "c".into(), obstacle_id: original.id.clone(), expected: Some(original.clone()), replacement: Some(replacement), before: None });
    let x = edit(Obstacle { x: fixture["x"].as_f64().unwrap(), ..original.clone() });
    let y = edit(Obstacle { y: fixture["y"].as_f64().unwrap(), ..original.clone() });
    let peer = applied(&base, &y);
    let merged = applied(&peer, &x);
    assert_eq!(merged.container("c").unwrap().obstacles[0].x, fixture["x"].as_f64().unwrap());
    assert_eq!(merged.container("c").unwrap().obstacles[0].y, fixture["y"].as_f64().unwrap());
    let inverse = x.inverse(&peer).unwrap();
    let restored = inverse.iter().rev().fold(merged, |head, op| applied(&head, op));
    assert_eq!(restored, peer);
    let conflict = edit(Obstacle { x: fixture["conflictX"].as_f64().unwrap(), ..original.clone() });
    let changed = applied(&base, &conflict);
    assert!(protocol::DiffAlgebra::is_empty(x.diff(&changed).diff()));
    assert!(x.inverse(&changed).unwrap().is_empty());
    let both = edit(Obstacle { x: fixture["x"].as_f64().unwrap(), y: fixture["y"].as_f64().unwrap(), ..original.clone() });
    assert!(protocol::DiffAlgebra::is_empty(both.diff(&changed).diff()));
    assert!(both.inverse(&changed).unwrap().is_empty());
    let delete = Nest3dMutation::ChangeObstacle(ChangeObstacle { container_id: "c".into(), obstacle_id: original.id.clone(), expected: Some(original), replacement: None, before: None });
    assert!(protocol::DiffAlgebra::is_empty(delete.diff(&peer).diff()));
}

#[test]
fn guarded_rule_edits_commute_and_undo_preserves_peer_settings() {
    let (base, _) = fixtures();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/rule-field-concurrency.json")).unwrap();
    let event = |name| -> Nest3dMutation {
        let mut edit = fixture[name].clone();
        edit["kind"] = serde_json::json!(name);
        parsed(&serde_json::json!({ "mutation": "changeRules", "edit": edit }))
    };
    for (first, second) in [(event("seed"), event("objective")), (event("balanceX"), event("balanceY"))] {
        let one = applied(&base, &first);
        let two = applied(&base, &second);
        let both = applied(&one, &second);
        assert_eq!(both, applied(&two, &first));
        let undo_first = first.inverse(&base).unwrap();
        assert_eq!(applied(&both, &undo_first[0]), two);
        let stale = first.diff(&one);
        assert!(protocol::DiffAlgebra::is_empty(stale.diff()));
        assert!(stale.messages().iter().any(|message| message.level >= semio_framework_diagnostic::Severity::Error));

        let mut delta = first.diff(&base).into_parts().0;
        delta.absorb(second.diff(&base).into_parts().0);
        assert_eq!(semio_os_kernel::apply_diff_cold(&delta, &base).unwrap(), both);
        assert_eq!(semio_os_kernel::apply_diff_cold(&delta.inverse(&base), &both).unwrap(), base);
    }
    let balance = event("balance");
    let adjusted = applied(&base, &event("balanceX"));
    assert!(protocol::DiffAlgebra::is_empty(balance.diff(&adjusted).diff()));
    assert!(balance.inverse(&adjusted).unwrap().is_empty());
    assert_eq!(applied(&base, &balance).rules.balance, None);
    assert_eq!(applied(&base, &event("workLimit")).rules.work_limit, None);
}

#[test]
fn binary_pack_metadata_tracks_authored_protocol_and_snapshot_schema() {
    use pack::snapshot::ArtifactPackMetadata;
    let protocol = <Nest3dSnapshot as ArtifactPack>::authored_pack_protocol().unwrap();
    assert!(protocol.starts_with(binary::snapshot::COMPONENT_PROTOCOL_SEMIO.as_bytes()));
    assert!(protocol.ends_with(include_bytes!("../../🧬️schema/📸️snapshot/🔣️.json")));
    assert!(Nest3dSnapshot::native_pack_schema_hash().is_some());
    let bytes = binary::snapshot::encode(&Nest3dSnapshot::default());
    assert_eq!(&bytes[..8], &[0x89, b'S', b'E', b'M', 0x0d, 0x0a, 0x1a, 0x0a]);
    let length = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    assert_eq!(&bytes[12..12 + length], b"nest.nest3d.pack v1");
    assert!(bytes.len() > 12 + length);
}
