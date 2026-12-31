//! 🧪️ Laws of the document, the mutations and the codecs over the committed language-neutral vectors.

use crate::diff::Nest2dDiff;
use crate::mutations::{inverse_nest2d_mutation, Nest2dMutation, KINDS};
use crate::schema::snapshot::*;
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};
use semio_os_kernel::{DiffBinary, DiffText, OpBinary, OpText};

struct Vector {
    name: &'static str,
    before: &'static str,
    mutation: &'static str,
    after: &'static str,
    diff: &'static str,
    outcome: &'static str,
}

macro_rules! vector {
    ($kind:literal, $case:literal) => {
        Vector {
            name: concat!($kind, "/", $case),
            before: include_str!(concat!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/", $kind, "/", $case, "/📸️snapshot/⬅️before/🔣️.json")),
            mutation: include_str!(concat!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/", $kind, "/", $case, "/🦠️mutation/🔣️.json")),
            after: include_str!(concat!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/", $kind, "/", $case, "/📸️snapshot/➡️after/🔣️.json")),
            diff: include_str!(concat!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/", $kind, "/", $case, "/🔺️diff/🔣️.json")),
            outcome: include_str!(concat!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/", $kind, "/", $case, "/🎯️outcome/🔣️.json")),
        }
    };
}

const VECTORS: &[Vector] = &[
    vector!("🧩️create-part", "🧩️adds-a-gusset"),
    vector!("🧩️create-part", "🚫️refuses-a-duplicate"),
    vector!("🗑️delete-part", "🗑️removes-and-unplaces"),
    vector!("🔢️set-part-quantity", "✏️lowers-the-quantity"),
    vector!("🟫️create-stock", "🟫️adds-a-remnant"),
    vector!("🧨️delete-stock", "🧨️removes-and-unplaces"),
    vector!("🔢️set-stock-quantity", "📐️lowers-the-quantity"),
    vector!("⚙️change-rules", "⚙️raises-the-spacing"),
    vector!("⚙️change-rules", "🟰️keeps-the-rules"),
    vector!("✋️move-placements", "✋️moves-and-places"),
    vector!("✋️move-placements", "🚫️refuses-a-missing-part"),
    vector!("🧲️set-placements", "🧲️replaces-the-layout"),
    vector!("📌️pin-placements", "📌️pins-two-copies"),
    vector!("🔓️unpin-placements", "🔓️releases-a-copy"),
    vector!("📤️unplace-placements", "📤️takes-a-copy-off"),
    vector!("🔁️replace-content", "🔁️imports-a-document"),
];

fn decode<T: semio_framework_value::FromValue>(text: &str) -> T {
    from_json_str(text, JsonMemberPolicy::Reject).expect("committed JSON decodes")
}

fn value(text: &str) -> serde_json::Value {
    serde_json::from_str(text).expect("committed JSON parses")
}

fn apply(snapshot: &Nest2dSnapshot, mutation: &Nest2dMutation) -> Nest2dSnapshot {
    semio_os_kernel::apply_mutation(snapshot, mutation).map(|(state, _)| state).expect("mutation applies")
}

#[test]
fn every_kind_has_a_vector() {
    for kind in KINDS {
        assert!(VECTORS.iter().any(|vector| vector.name.contains(kind)), "{kind} has no committed vector");
    }
}

#[test]
fn vectors_hold() {
    for vector in VECTORS {
        let before: Nest2dSnapshot = decode(vector.before);
        let mutation: Nest2dMutation = decode(vector.mutation);
        assert_eq!(value(&to_json_string(&before)), value(vector.before), "{}: before is canonical", vector.name);
        assert_eq!(value(&to_json_string(&mutation)), value(vector.mutation), "{}: mutation is canonical", vector.name);
        let raised = <Nest2dMutation as semio_os_kernel::ColdMutation<Nest2dSnapshot>>::diff(&mutation, &before);
        assert_eq!(value(&to_json_string(raised.diff())), value(vector.diff), "{}: diff", vector.name);
        let outcome = value(vector.outcome);
        let declared: Vec<(String, String)> = outcome["messages"].as_array().into_iter().flatten().map(|row| (row["level"].as_str().unwrap_or_default().into(), row["code"].as_str().unwrap_or_default().into())).collect();
        let produced: Vec<(String, String)> = raised.messages().iter().map(|message| (value(&to_json_string(&message.level)).as_str().unwrap_or_default().into(), message.code.0.clone())).collect();
        assert_eq!(produced, declared, "{}: diagnostics", vector.name);
        let committed: Nest2dDiff = decode(vector.diff);
        let after: Nest2dSnapshot = decode(vector.after);
        assert_eq!(semio_os_kernel::apply_diff_cold(&committed, &before).expect("committed diff applies"), after, "{}: committed diff", vector.name);
        if outcome["status"] == "rejected" {
            assert_eq!(before, after, "{}: a rejected mutation changes nothing", vector.name);
            assert!(inverse_nest2d_mutation(&before, &mutation).expect("inverse").is_empty(), "{}", vector.name);
            continue;
        }
        let applied = apply(&before, &mutation);
        assert_eq!(applied, after, "{}: after", vector.name);
        assert!(validate_snapshot(&applied).is_ok(), "{}: after is valid", vector.name);
        let restored = inverse_nest2d_mutation(&before, &mutation).expect("inverse").iter().rev().fold(applied, |state, step| apply(&state, step));
        assert_eq!(restored, before, "{}: inverse", vector.name);
    }
}

#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    for vector in VECTORS.iter().filter(|vector| value(vector.outcome)["status"] != "rejected") {
        semio_os_kernel::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&decode::<Nest2dMutation>(vector.mutation), &decode::<Nest2dSnapshot>(vector.before)).await;
    }
}

#[test]
fn every_codec_round_trips() {
    for vector in VECTORS {
        let mutation: Nest2dMutation = decode(vector.mutation);
        assert_eq!(Nest2dMutation::parse_op(&mutation.print_op()).expect("op text parses"), mutation, "{}", vector.name);
        assert_eq!(Nest2dMutation::decode_op(&mutation.encode_op().expect("op encodes")).expect("op decodes"), mutation, "{}", vector.name);
        let diff: Nest2dDiff = decode(vector.diff);
        assert_eq!(Nest2dDiff::parse_diff(&diff.print_diff()).expect("diff text parses"), diff, "{}", vector.name);
        assert_eq!(Nest2dDiff::decode_diff(&diff.encode_diff().expect("diff encodes")).expect("diff decodes"), diff, "{}", vector.name);
        for text in [vector.before, vector.after] {
            let snapshot: Nest2dSnapshot = decode(text);
            let printed = pack::snapshot::ArtifactDsl::print_dsl(&snapshot);
            assert_eq!(<Nest2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&printed).expect("document text parses"), snapshot, "{}", vector.name);
            let packed = pack::snapshot::ArtifactPack::encode_pack(&snapshot);
            assert_eq!(<Nest2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&packed).expect("pack decodes"), snapshot, "{}", vector.name);
        }
    }
}

#[test]
fn a_text_document_that_breaks_an_invariant_is_refused() {
    let mut snapshot: Nest2dSnapshot = decode(VECTORS[0].before);
    snapshot.parts.reverse();
    let printed = pack::snapshot::ArtifactDsl::print_dsl(&snapshot);
    assert!(<Nest2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&printed).is_err());
}

#[test]
fn sqlite_round_trips_and_an_independent_engine_reads_it() {
    use pack::snapshot::ArtifactSqliteSnapshot as _;
    use semio_framework_test_original_snapshot_owners as owners;
    use semio_os_kernel::sqlite_snapshot::{export_sqlite_database, import_sqlite_database, SqliteDatabaseLimits};
    use std::io::Write;
    use std::process::{Command, Stdio};
    for vector in VECTORS {
        for text in [vector.before, vector.after] {
            let snapshot: Nest2dSnapshot = decode(text);
            let database = owners::with_sqlite_recipient(SqliteDatabaseLimits::default(), &mut |_| true, |control| snapshot.to_sqlite_database(control)).expect("projects");
            let bytes = export_sqlite_database(&database, SqliteDatabaseLimits::default(), &mut |_| true).expect("exports");
            let script = "import{Database}from'bun:sqlite';const d=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()));if(d.query('PRAGMA integrity_check').get().integrity_check!=='ok'||d.query('PRAGMA foreign_key_check').all().length)throw Error('integrity');process.stdout.write(String(d.query('SELECT count(*) AS n FROM nest2d_placement').get().n));";
            let mut child = Command::new("bun").args(["-e", script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("bun starts");
            child.stdin.take().expect("stdin").write_all(&bytes).expect("writes");
            let output = child.wait_with_output().expect("bun runs");
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            assert_eq!(String::from_utf8_lossy(&output.stdout), snapshot.placements.len().to_string(), "{}", vector.name);
            let imported = import_sqlite_database(&bytes, SqliteDatabaseLimits::default(), &mut |_| true).expect("imports");
            let restored = owners::with_sqlite_recipient(SqliteDatabaseLimits::default(), &mut |_| true, |control| Nest2dSnapshot::from_sqlite_database(&imported, control)).expect("reconstructs");
            assert_eq!(restored, snapshot, "{}", vector.name);
        }
    }
}

#[test]
fn contour_areas_are_exact() {
    let arc = |to: Nest2dPoint| Nest2dSegment::Arc(Nest2dArcSegment { to, bulge: 1.0 });
    let disc = Nest2dContour { start: [10.0, 0.0], segments: vec![arc([-10.0, 0.0]), arc([10.0, 0.0])] };
    assert!((contour_area(&disc) - std::f64::consts::PI * 100.0).abs() < 1e-9);
    let flat = Nest2dContour { start: [0.0, 0.0], segments: vec![Nest2dSegment::Line(Nest2dLineSegment { to: [5.0, 0.0] })] };
    assert!(validate_contour(&flat, "flat").is_err());
    assert!(validate_contour(&disc, "disc").is_ok());
}
