use crate::editor::forms::commands::import_table_file::ImportTableFile;
use crate::editor::forms::unit_tests::context::{dispatch, forms_app};
use crate::editor::forms::FormsCommand;
use crate::forms_steps;

const EDIT: &str = "id,stepId,stepTitle,label,kind\r\nimported-b,imported,Imported,Second,text\r\nimported-a,imported,Imported,First,number\r\nbroken,imported,Imported,No kind,\r\n";

/// 📋️ A responses-only file produces only response events on an existing form.
#[semio_framework_async_macros::async_test]
async fn table_import_leaves_the_design_out_of_response_events() {
    use crate::editor::forms::commands::import_table_file::{import_mutations, merge};
    use crate::op::FormMutation;
    let app = forms_app().await;
    let base = app.snapshot().expect("projection");
    let rows = b"responseId,submittedAt,definitionVersion\r\nresponse-first,1700000000000,1\r\nresponse-second,1700000000001,1\r\n";
    let merged = merge(&base, "responses.csv", rows).expect("responses");
    assert!(merged.issues.is_empty());
    let operations = import_mutations(&base, &merged);
    assert!(matches!(operations.as_slice(), [FormMutation::CommitResponse(first), FormMutation::CommitResponse(second)] if first.response.id == "response-first" && second.response.id == "response-second"));
}

/// 📣️ Completed no-op imports give distinct window feedback in both supported locales.
#[semio_framework_async_macros::async_test]
async fn table_import_feedback_distinguishes_changes_from_no_changes() {
    use crate::editor::forms::commands::import_table_file::{edit, import_mutations, merge};
    use semio_plugin::{Effect, ViewModel};
    use semio_ui_locale::{Locale, Terminology};
    let app = forms_app().await;
    let base = app.snapshot().expect("projection");
    let feedback: serde_json::Value = serde_json::from_str(include_str!("🔣️feedback.json")).expect("feedback fixture");
    let unchanged = "stepId,id,kind\r\n";
    let changed = "stepId,id,kind\r\nnotice-step,notice-question,text\r\n";
    for (state, payload) in [("complete", changed), ("unchanged", unchanged)] {
        let merged = merge(&base, "feedback.csv", payload.as_bytes()).expect("table");
        assert!(merged.issues.is_empty());
        assert_eq!(import_mutations(&base, &merged).is_empty(), state == "unchanged");
        for (locale, language) in [(Locale::En, "en"), (Locale::De, "de")] {
            let view = ViewModel::new(locale, Terminology::Native);
            let output = edit(&base, "feedback.csv", &merged, Some(&view));
            let expected = format!("feedback.csv: {}", feedback[state][language].as_str().expect("translation"));
            assert!(matches!(output.effects.as_slice(), [Effect::Notify { message }] if message == &expected));
        }
        assert!(edit(&base, "feedback.csv", &merged, None).effects.is_empty());
    }
}

/// 📥️ One import is one edit: it adds the rows it can read, keeps every existing step, and importing the same file again changes nothing.
#[semio_framework_async_macros::async_test]
async fn importing_a_definition_file_merges_it_into_the_form() {
    let mut app = forms_app().await;
    let before = forms_steps(&app.snapshot().expect("projection")).to_vec();
    let command = FormsCommand::ImportTableFile(ImportTableFile { name: "edit.csv".into(), payload: EDIT.into() });
    dispatch(&mut app, command.clone()).await;
    let after = forms_steps(&app.snapshot().expect("projection")).to_vec();
    assert_eq!(after[..before.len()], before[..]);
    let imported = after.iter().find(|step| step.id == "imported").expect("the imported step");
    assert_eq!(imported.blocks.iter().map(|block| block.id.as_str()).collect::<Vec<_>>(), ["imported-b", "imported-a"]);
    dispatch(&mut app, command).await;
    assert_eq!(forms_steps(&app.snapshot().expect("projection")).to_vec(), after);
}

#[test]
fn opened_file_cursor_matches_shared_decode_vectors_and_standalone() {
    use crate::editor::forms::commands::import_table_file::{opened_file_bytes, OpenedFileReader};
    use semio_framework_test_fixtures::fixture_text;
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/table-import-decode.json")).expect("fixture");
    for case in cases.as_array().expect("cases") {
        let payload = case["payload"].as_str().expect("payload");
        let expected = case["expected"].as_str();
        let result = OpenedFileReader::new(payload).and_then(|mut reader| loop { if let Some(bytes) = reader.advance(payload)? { break Ok(bytes); } });
        if let Some(expected) = expected {
            assert_eq!(result.expect("decode"), expected.as_bytes(), "{}", case["name"]);
            assert_eq!(opened_file_bytes(payload).expect("standalone"), expected.as_bytes(), "{}", case["name"]);
        } else {
            assert!(result.is_err(), "{}", case["name"]);
            assert!(opened_file_bytes(payload).is_err(), "{}", case["name"]);
        }
    }
}

#[test]
fn opened_file_cursor_yields_and_rejects_midstream_padding() {
    use crate::editor::forms::commands::import_table_file::{opened_file_bytes, OpenedFileReader};
    let text = "é".repeat(80_000);
    for payload in [text.clone(), format!("data:application/octet-stream;base64,{}", semio_framework_io_base64::base64_standard_encode(text.as_bytes()))] {
        let mut reader = OpenedFileReader::new(&payload).expect("reader");
        let mut turns = 0;
        let output = loop { turns += 1; if let Some(bytes) = reader.advance(&payload).expect("decode") { break bytes; } };
        assert!(turns > 1);
        assert_eq!(output, opened_file_bytes(&payload).expect("standalone"));
        assert!(reader.advance(&payload).is_err());
    }
    let payload = format!("data:application/octet-stream;base64,{}YQ==Yg==", "YWFh".repeat(16_383));
    assert!(opened_file_bytes(&payload).is_err());
    let mut reader = OpenedFileReader::new(&payload).expect("reader");
    let result = loop { match reader.advance(&payload) { Ok(None) => continue, other => break other } };
    assert!(result.is_err());
}

#[test]
fn retained_decode_turns_fit_the_payload_derived_work_bound() {
    use crate::editor::forms::commands::import_table_file::{work_items, OpenedFileReader};
    for size in [0, 1, 2, 3, 49_151, 49_152, 49_153, 2 * 1024 * 1024] {
        let bytes = vec![b'x'; size];
        let payload = format!("data:application/octet-stream;base64,{}", semio_framework_io_base64::base64_standard_encode(&bytes));
        let mut reader = OpenedFileReader::new(&payload).expect("reader");
        let mut turns = 0;
        let output = loop { turns += 1; if let Some(output) = reader.advance(&payload).expect("decode") { break output; } };
        assert_eq!(output, bytes);
        assert!(turns + 4 <= work_items("table.csv", payload.len(), 0), "{size}: {turns}");
    }
}

#[test]
fn opened_file_cursor_can_be_cancelled_before_completion() {
    use crate::editor::forms::commands::import_table_file::OpenedFileReader;
    let payload = "x".repeat(200_000);
    let mut reader = OpenedFileReader::new(&payload).expect("reader");
    assert!(reader.advance(&payload).expect("first turn").is_none());
    reader.cancel();
    assert!(reader.advance(&payload).is_err());
}

#[test]
fn retained_delimited_work_bound_covers_decode_and_every_parser_turn() {
    use crate::editor::forms::commands::import_table_file::{work_items, OpenedFileReader, TABLE_IMPORT_DECODE_SLICE};
    use semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::DelimitedTableReader;
    for name in ["table.csv", "table.tsv"] {
        for text in ["id,name\nr1,Zürich\n".to_string(), "\n".repeat(80_000)] {
            let encoded = format!("data:application/octet-stream;base64,{}", semio_framework_io_base64::base64_standard_encode(text.as_bytes()));
            for payload in [&text, &encoded] {
                let mut turns = 0;
                let mut input = OpenedFileReader::new(payload).expect("input");
                let bytes = loop { turns += 1; if let Some(bytes) = input.advance(payload).expect("decode") { break bytes; } };
                let mut reader = DelimitedTableReader::new(name, bytes).expect("parser");
                loop { turns += 1; if reader.advance(TABLE_IMPORT_DECODE_SLICE).expect("parse") { break; } }
                assert!(turns + 4 <= work_items(name, payload.len(), 0), "{name} {}: {turns}", payload.len());
            }
        }
    }
}
