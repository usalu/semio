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
    assert_eq!(checked, fixtures().1.len());
}

#[test]
fn the_python_oracle_accepts_every_vector() {
    let report = run(python(), &[subset().join("🔮️oracles/🐍️.py").as_os_str(), "vectors".as_ref(), subset().join("🧪️tests/🧫️fixtures/🧬️mutations").as_os_str()], &[]);
    assert_eq!(report["failed"], serde_json::json!([]));
    assert_eq!(report["checked"], fixtures().1.len());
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
fn the_sqlite_host_bounds_and_validates_every_document() {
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
    assert_eq!(report["checked"], fixtures().1.len());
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
        let bytes = Nest3dMutation::CreatePart(crate::schema::mutations::create_part::CreatePart { part }).encode_op().unwrap().len();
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
