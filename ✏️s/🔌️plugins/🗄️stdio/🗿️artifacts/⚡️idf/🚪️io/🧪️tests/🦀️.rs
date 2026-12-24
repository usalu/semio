//! 🧪️ Text syntax vectors, a published EnergyPlus example file, hostile inputs and the registered carrier routes.
use super::*;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_test_original_snapshot_owners::{io_run, with_original_native};
use semio_os_kernel::io::io_mechanism::{io_entries, io_identify, io_register, io_route};
use semio_os_kernel::sqlite_snapshot::SqliteDatabaseLimits;

const VECTORS: &str = include_str!("🧫️fixtures/📝️text.json");
const EXAMPLE: &str = include_str!("🧫️fixtures/1ZoneUncontrolled.idf");

fn parse(source: &str) -> Result<IdfSnapshot, text::IdfError> {
    text::parse(source, &mut || true)
}

fn write(snapshot: &IdfSnapshot) -> Result<String, text::IdfError> {
    text::write(snapshot, &mut || true)
}

fn json(snapshot: &IdfSnapshot) -> serde_json::Value {
    serde_json::from_str(&semio_framework_pack_json::to_json_string(snapshot)).expect("independent JSON reader")
}

#[test]
fn text_vectors_parse_to_the_neutral_snapshot_and_survive_export() {
    let vectors: serde_json::Value = serde_json::from_str(VECTORS).unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let snapshot = parse(case["text"].as_str().unwrap()).unwrap();
        assert_eq!(json(&snapshot), case["snapshot"], "{}", case["name"]);
        assert_eq!(parse(&write(&snapshot).unwrap()).unwrap(), snapshot, "{}", case["name"]);
    }
    for case in vectors["invalid"].as_array().unwrap() {
        assert_eq!(parse(case["text"].as_str().unwrap()).unwrap_err().code, case["code"].as_str().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn published_example_file_round_trips_exactly_after_the_first_export() {
    let snapshot = parse(EXAMPLE).unwrap();
    let version = snapshot.objects.iter().find(|object| object.class.value == "Version").expect("version object");
    assert!(!version.fields[0].value.is_empty());
    let code: String = EXAMPLE.lines().map(|line| line.split('!').next().unwrap()).collect::<Vec<_>>().join("\n");
    assert_eq!(snapshot.objects.len(), code.matches(';').count());
    assert_eq!(snapshot.objects.iter().map(|object| object.fields.len() + 1).sum::<usize>(), code.matches([',', ';']).count());
    let comments = snapshot.objects.iter().flat_map(|object| std::iter::once(&object.class).chain(&object.fields)).map(|field| field.leading_comments.len() + usize::from(field.comment.is_some())).sum::<usize>() + snapshot.trailing_comments.len();
    assert_eq!(comments, EXAMPLE.lines().filter(|line| line.contains('!')).count());
    let exported = write(&snapshot).unwrap();
    let restored = parse(&exported).unwrap();
    assert_eq!(restored, snapshot);
    assert_eq!(write(&restored).unwrap(), exported);
}

#[test]
fn truncated_oversized_and_unrepresentable_inputs_are_refused() {
    let exported = write(&parse(EXAMPLE).unwrap()).unwrap();
    let last = exported.rfind(';').unwrap();
    assert_eq!(parse(&exported[..last]).unwrap_err().code, "stdio.idf.unterminated-object");
    for end in (0..exported.len()).step_by(211).filter(|end| exported.is_char_boundary(*end)) {
        let _ = parse(&exported[..end]);
    }
    assert_eq!(parse(&"!".repeat(text::MAX_BYTES + 1)).unwrap_err().code, "stdio.idf.byte-limit");
    assert_eq!(parse(&format!("Zone,{};", "a".repeat(text::MAX_FIELD_BYTES + 1))).unwrap_err().code, "stdio.idf.field-byte-limit");
    assert_eq!(parse(&format!("Zone{};", ",".repeat(text::MAX_FIELDS + 8))).unwrap_err().code, "stdio.idf.field-limit");
    for value in ["a,b", "a;b", "a!b", "a\nb", " a"] {
        let mut snapshot = parse("Zone,x;").unwrap();
        snapshot.objects[0].fields[0].value = value.into();
        assert_eq!(write(&snapshot).unwrap_err().code, "stdio.idf.unrepresentable-value", "{value:?}");
    }
    let mut snapshot = parse("Zone,x;").unwrap();
    snapshot.trailing_comments.push("two\nlines".into());
    assert_eq!(write(&snapshot).unwrap_err().code, "stdio.idf.unrepresentable-comment");
}

#[test]
fn sniffing_claims_idf_and_nothing_else() {
    assert_eq!(sniff_text(EXAMPLE), Confidence::High);
    assert_eq!(sniff_text("Zone,A;"), Confidence::Medium);
    assert_eq!(sniff_text(&format!("Version,25.2;\n{}", "Zone,A;\n".repeat(20_000))), Confidence::High);
    for foreign in ["", "{\"Version\": 1}", "a,b,c\n1,2,3\n", "ISO-10303-21;\nHEADER;\nENDSEC;", "body { color: red; }", "Zone,A"] {
        assert_eq!(sniff_text(foreign), Confidence::None, "{foreign:?}");
    }
}

#[test]
fn native_packs_round_trip_and_reject_truncation() {
    let snapshot = parse(EXAMPLE).unwrap();
    let pack = snapshot.encode_pack();
    assert_eq!(IdfSnapshot::decode_pack(&pack).unwrap(), snapshot);
    assert!(IdfSnapshot::decode_pack(&pack[..pack.len() / 2]).is_err());
}

#[semio_framework_async_macros::async_test]
async fn registered_routes_carry_the_example_file_both_ways() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📇️descriptor-parity.json")).unwrap();
    let described: Vec<_> = super::io_entries().iter().map(|entry| serde_json::json!({"from": dialect(entry.from), "into": dialect(entry.into), "fidelity": format!("{:?}", entry.fidelity).to_lowercase(), "sniffs": entry.sniff.is_some()})).collect();
    assert_eq!(serde_json::Value::Array(described), fixture["entries"]);
    io_register(super::io_entries()).unwrap();
    assert!(io_entries().iter().any(|entry| entry.into == ArtifactDialect::from(IDF_DIALECT)));
    let carrier = ArtifactDialect::from(CARRIER_TEXT);
    let native = ArtifactDialect::from(IDF_DIALECT);
    let source = IoPayload::Text(EXAMPLE.into());
    assert_eq!(io_identify(&source).await.first(), Some(&(native.clone(), Confidence::High)));
    let import = io_route(&carrier, &native, 1).await.unwrap().value;
    let packed = io_run(&import, source, SqliteDatabaseLimits::default(), &mut |_| true).await.unwrap().value;
    let IoPayload::Binary(bytes) = &packed else { panic!("native pack") };
    assert_eq!(IdfSnapshot::decode_pack(bytes).unwrap(), parse(EXAMPLE).unwrap());
    let export = io_route(&native, &carrier, 1).await.unwrap().value;
    let written = io_run(&export, packed, SqliteDatabaseLimits::default(), &mut |_| true).await.unwrap().value;
    assert_eq!(written, IoPayload::Text(write(&parse(EXAMPLE).unwrap()).unwrap()));
    let entry = &super::io_entries()[0];
    assert!(with_original_native(|control| (entry.run)(&IoPayload::Text("Zone,A".into()), control)).is_err());
    let older = with_original_native(|control| (entry.run)(&IoPayload::Text("Version,9.6;".into()), control)).unwrap();
    assert_eq!(older.diagnostics.len(), 1);
}

fn dialect(dialect: Dialect) -> serde_json::Value {
    serde_json::json!({"artifactKind": dialect.artifact_kind, "standard": dialect.standard.0, "subset": dialect.subset.0})
}
