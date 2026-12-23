"""Extends the existing sequence tests for the new formats and commands (run once from the repo root)."""
import json, pathlib
art = pathlib.Path("✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence")
subset = art / "🏅️standards/🔖️1/🪆️subsets/✳️any"
io = subset / "🚪️io"

def edit(path, old, new, count=1):
    source = path.read_text()
    assert old in source, f"{path}: {old[:70]!r}"
    path.write_text(source.replace(old, new, count))

# descriptor parity: fixture and TypeScript twin, appended so existing indices hold
fixture = io / "🧪️tests/🧫️fixtures/📇️descriptor-parity.json"
data = json.loads(fixture.read_text())
sequence = data["entries"][0]["from"]
for kind, standard in (("s.stdio.tsv", "iana"), ("s.stdio.xlsx", "ecma-376")):
    other = {"artifactKind": kind, "standard": standard, "subset": "*"}
    data["entries"].append({"from": sequence, "into": other, "fidelity": "Lossy", "sniffs": False})
    data["entries"].append({"from": other, "into": sequence, "fidelity": "Lossy", "sniffs": True})
fixture.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n")
typescript = io / "🟦️.ts"
edit(typescript, "const TXT = CARRIER_TEXT;", 'const TSV = parseDialectCoordinate("s.stdio.tsv@iana/*");\nconst XLSX = parseDialectCoordinate("s.stdio.xlsx@ecma-376/*");\nconst TXT = CARRIER_TEXT;')
edit(typescript, '  { from: TXT, into: SEQUENCE, fidelity: "Exact", sniffs: true },\n', '''  { from: TXT, into: SEQUENCE, fidelity: "Exact", sniffs: true },
  { from: SEQUENCE, into: TSV, fidelity: "Lossy", sniffs: false },
  { from: TSV, into: SEQUENCE, fidelity: "Lossy", sniffs: true },
  { from: SEQUENCE, into: XLSX, fidelity: "Lossy", sniffs: false },
  { from: XLSX, into: SEQUENCE, fidelity: "Lossy", sniffs: true },
''')

# carrier contract: the csv hop now carries the whole step table, tsv and xlsx hops round trip
carrier = io / "🧪️tests/🔬️carrier-contract/🦀️.rs"
source = carrier.read_text()
start = source.index("        assert!(csv.has_header,")
end = source.index("        let inferred = <crate::schema::inferences")
source = source[:start] + '''        assert!(csv.has_header, "the step table has a header record");
        let steps = row["fixture"]["steps"].as_array().expect("steps");
        assert_eq!(csv.records.len(), steps.len() + 1);
        for (record, step) in csv.records.iter().skip(1).zip(steps) {
            assert_eq!(record.fields.len(), crate::standards::v1::subsets::any::io::exchange::COLUMNS.len());
            assert_eq!(record.fields[0].value, step["id"].as_str().expect("step id"));
            assert_eq!(record.fields[1].value, step["kind"].as_str().expect("step kind"));
            assert_eq!(oracle(&record.fields[2].value), oracle(&step["params"].to_string()));
        }
        table_hop::<export::csv::v_rfc4180::any::SequenceIntoCsv, import::csv::v_rfc4180::any::CsvIntoSequence>(&snapshot);
        table_hop::<export::tsv::v_iana::any::SequenceIntoTsv, import::tsv::v_iana::any::TsvIntoSequence>(&snapshot);
        table_hop::<export::xlsx::v_ecma_376::any::SequenceIntoXlsx, import::xlsx::v_ecma_376::any::XlsxIntoSequence>(&snapshot);
''' + source[end:]
source = source.replace('''#[semio_framework_async_macros::async_test]
async fn sequence_carrier_contracts''', '''/// 🔁️ One registered export hop and its import hop rebuild the steps and edges without a warning.
fn table_hop<S: Serializer<SequenceSnapshot>, D: Deserializer<SequenceSnapshot>>(snapshot: &SequenceSnapshot) {
    let exported = semio_framework_test_original_snapshot_owners::with_encoding(|owner| semio_framework_async::poll::resolve_ready(S::serialize(snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), &mut semio_os_kernel::io::io_mechanism::IoRunControl::encoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("export");
    assert!(exported.diagnostics.is_empty(), "{:?}", exported.diagnostics);
    let imported = semio_framework_test_original_snapshot_owners::with_decoding(|owner| semio_framework_async::poll::resolve_ready(D::deserialize(&exported.value, &mut semio_os_kernel::io::io_mechanism::IoRunControl::decoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("import");
    assert!(imported.diagnostics.is_empty(), "{:?}", imported.diagnostics);
    let restored = neural_engine::ColdOwner::new(imported.value);
    assert_eq!(neural_engine::ColdOwner::new(restored.to_host_snapshot()), neural_engine::ColdOwner::new(snapshot.to_host_snapshot()));
}

#[semio_framework_async_macros::async_test]
async fn sequence_carrier_contracts''')
carrier.write_text(source)

unit = subset / "✏️editor/🧪️tests/🔬️unit/🦀️.rs"
edit(unit, '''        SequenceCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "demo".into() }),
    ]''', '''        SequenceCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "demo".into() }),
        SequenceCommand::ExportSequence(export_sequence::ExportSequence { format: "csv".into() }),
        SequenceCommand::LoadSequenceRequest(load_sequence_request::LoadSequenceRequest {}),
        SequenceCommand::ImportSequenceFile(import_sequence_file::ImportSequenceFile { name: "a.csv".into(), payload: "id\\na\\n".into() }),
    ]''')
source = unit.read_text()
at = source.index("use crate::editor::sequence::commands::example::set_active_example;")
source = source[:at] + "use crate::editor::sequence::commands::media::{export_sequence, import_sequence_file, load_sequence_request};\n" + source[at:]
source += '''
//#region 🔖️FileCommands
/// 📤️ LAW: every format of the export choice answers one download and leaves the document alone; the picker asks for every import extension.
#[semio_framework_async_macros::async_test]
async fn export_and_open_commands_answer_host_effects() {
    use semio_plugin::Effect;
    let mut app = context::new_app().await;
    for format in ["csv", "tsv", "xlsx", "md", "json", "txt"] {
        let result = context::dispatch(&mut app, SequenceCommand::ExportSequence(export_sequence::ExportSequence { format: format.into() })).await;
        assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::DownloadMediaExport { filename, data, .. } if filename == &format!("sequence.{format}") && !data.is_empty())), "{format}: {:?}", result.requested_effects);
    }
    let result = context::dispatch(&mut app, SequenceCommand::LoadSequenceRequest(load_sequence_request::LoadSequenceRequest {})).await;
    assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::RequestFileOpen { import_action, accept, .. } if import_action == "importSequenceFile" && accept == ".csv,.tsv,.xlsx,.md,.json,.txt")), "{:?}", result.requested_effects);
}

/// 📥️ LAW: an opened file replaces the steps and edges of the live document and announces what it lost.
#[semio_framework_async_macros::async_test]
async fn an_opened_file_replaces_the_sequence_and_names_its_losses() {
    use semio_plugin::Effect;
    let mut app = context::new_app().await;
    let payload = "id,kind,note,edges\\nalpha,log.print,x,\\"[{\\"\\"id\\"\\":\\"\\"edge-7\\"\\",\\"\\"to\\"\\":\\"\\"beta\\"\\"}]\\"\\nbeta,state.set,y,\\n";
    let result = context::dispatch(&mut app, SequenceCommand::ImportSequenceFile(import_sequence_file::ImportSequenceFile { name: "steps.csv".into(), payload: payload.into() })).await;
    assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::Notify { message } if message.contains("note"))), "{:?}", result.requested_effects);
    let live = context::live_host_snapshot(&app).await;
    assert_eq!(live.steps.iter().map(|step| (step.id.as_str(), step.kind.as_str())).collect::<Vec<_>>(), [("alpha", "log.print"), ("beta", "state.set")]);
    assert_eq!(live.edges.iter().map(|edge| (edge.id.as_str(), edge.from.as_str(), edge.to.as_str())).collect::<Vec<_>>(), [("edge-7", "alpha", "beta")]);
}
//#endregion 🔖️FileCommands
'''
unit.write_text(source)

# command tests without a mounted app
tests = subset / "✏️editor/🎮️commands/📤️media/🧪️tests/🔬️unit/🦀️.rs"
tests.parent.mkdir(parents=True, exist_ok=True)
tests.write_text('''use super::*;

#[test]
fn an_oversized_or_unreadable_file_is_refused() {
    let current = SequenceWorkingScene::default();
    assert!(import_leaves(&current, "a.csv", &vec![b'a'; SEQUENCE_FILE_RAW_BYTES as usize + 1]).is_err());
    assert!(import_leaves(&current, "a.pdf", b"%PDF").is_err());
    assert!(export_effects(&SequenceHostSnapshot { schema: String::new(), steps: Vec::new(), edges: Vec::new() }, "pdf", None).is_err());
}

#[test]
fn a_data_url_and_plain_text_are_the_same_file() {
    assert_eq!(opened_file_bytes("data:text/csv;base64,aWQKYQo=").unwrap(), b"id\\na\\n");
    assert_eq!(opened_file_bytes("id\\na\\n").unwrap(), b"id\\na\\n");
}

#[test]
fn a_loss_notice_speaks_the_view_language() {
    let losses = [Loss { code: "sequence.exchange.separator", place: "row 2".into() }];
    let text = |german| match loss_notice(&losses, german) {
        Some(Effect::Notify { message }) => message,
        other => panic!("{other:?}"),
    };
    assert!(text(Some(false)).contains("line break"));
    assert!(text(Some(true)).contains("Zeilenumbruch"));
    assert!(text(None).contains("line break") && text(None).contains("Zeilenumbruch"));
    assert!(loss_notice(&[], Some(true)).is_none());
}
''')

# md and json leaves use the shared carriers
for path, old, new in (
    (io / "📤️export/🧵️serializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🦀️.rs", '''        let literal = semio_framework_pack_json::to_json_string(&fixture);
        let md = MdSnapshot { schema: STDIO_MD_DOCUMENT_SCHEMA.into(), blocks: vec![MdBlock::CodeBlock { info: Some("json".into()), literal }] };''', '''        let md = MdSnapshot { schema: STDIO_MD_DOCUMENT_SCHEMA.into(), blocks: md_blocks_of(&fixture) };'''),
    (io / "📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs", '''        let raw = semio_framework_value::ToValue::to_value(&fixture);
        let bytes = semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&raw)).into_bytes();''', '''        let bytes = json_of(&fixture).into_bytes();'''),
):
    edit(path, old, new)
    name = "md_blocks_of" if "md_blocks_of" in new else "json_of"
    edit(path, "use crate::SequenceSnapshot;", f"use crate::standards::v1::subsets::any::io::exchange::{name};\nuse crate::SequenceSnapshot;")
edit(io / "📤️export/🧵️serializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🦀️.rs", "use semio_s_artifact_stdio_md::schema::snapshot::MdBlock;\n", "")
