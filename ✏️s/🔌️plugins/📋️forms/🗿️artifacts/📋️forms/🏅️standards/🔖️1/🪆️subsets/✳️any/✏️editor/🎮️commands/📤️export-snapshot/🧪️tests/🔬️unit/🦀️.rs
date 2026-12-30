use crate::standards::v1::subsets::any::io::text::snapshot as forms_dsl;
use semio_plugin::Effect;
use crate::editor::forms::commands::export_snapshot::*;
use crate::editor::forms::commands::import_form::plan::read_import;
use crate::editor::forms::unit_tests::context::{forms_app, settle};
use crate::editor::forms::FormsCommand;
use crate::FormsSnapshot;
use semio_plugin::artifact_app_laws::meta;
use semio_plugin::PluginApp;
use semio_framework_test_fixtures::fixture_text;

/// 📤️ On a MOUNTED app `InvocationResult.requested_effects` is empty — the host effect rides the
/// settled publication receipt, not the dispatch return — so the download effect is read there.
#[semio_framework_async_macros::async_test]
async fn export_snapshot_downloads_the_forms_dsl_text() {
    let mut app = forms_app().await;
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &FormsCommand::ExportSnapshot(ExportSnapshot::default()), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
    let receipt = settle(&mut app).await;
    let (filename, data) = receipt.effects.iter().find_map(|effect| match effect {
        semio_framework::kernel::Effect::DownloadMediaExport { filename, data, .. } => Some((filename, data)),
        _ => None,
    }).expect("Export Form download");
    assert_eq!(filename, &format!("{}.forms", app.snapshot().unwrap().id));
    let decoded = forms_dsl::parse_dsl(data).expect("export is a valid native Forms document");
    assert_eq!(decoded, app.snapshot().unwrap());
}

fn downloaded(subject: &FormsSnapshot, format: &str, responses: bool) -> (String, Vec<u8>) {
    let mut export = BackupExport::new(subject);
    let payload = ExportSnapshot { format: format.into(), responses: Some(responses), ..Default::default() };
    let mut turns = 0;
    let emit = loop {
        turns += 1;
        if let Some(emit) = export.advance(&payload, subject).expect("backup") { break emit; }
    };
    assert_eq!(turns, if responses { BackupExport::work_items(subject) } else { 1 }, "one response per turn");
    assert!(export.is_empty());
    let Some(Effect::DownloadMediaExport { filename, data, encoding, .. }) = emit.effects.into_iter().next() else { panic!("a download") };
    let bytes = if encoding.is_some() { semio_framework_io_base64::base64_standard_decode(&data).expect("base64") } else { data.into_bytes() };
    (filename, bytes)
}

/// 💾️ Whatever the backup writes, the import reads: every format, with and without responses.
#[test]
fn every_backup_format_reads_back() {
    let subject: FormsSnapshot = semio_framework_pack_json::from_json_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🔬️contract/💾️persistence/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(!subject.responses.is_empty(), "the fixture carries responses");
    for format in ["forms", "json", "zip"] {
        for responses in [true, false] {
            let (name, bytes) = downloaded(&subject, format, responses);
            assert!(name.ends_with(format), "{name}");
            let read = read_import(&name, &bytes).unwrap_or_else(|problem| panic!("{format} {responses}: {problem:?}"));
            assert!(!read.append);
            assert_eq!(read.title, subject.title, "{format}");
            assert_eq!(read.definition, subject.definition, "{format}");
            assert_eq!(read.responses, if responses { subject.responses.clone() } else { Vec::new() }, "{format}");
        }
    }
    let mut export = BackupExport::new(&subject);
    export.cancel();
    assert!(export.is_empty());
    assert!(export.advance(&ExportSnapshot::default(), &subject).is_err());
}

/// 🔢️ JSON has one number type, so `120` and `120.0` name the same value.
fn numbers(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Number(number) => serde_json::json!(number.as_f64()),
        serde_json::Value::Array(items) => serde_json::Value::Array(items.into_iter().map(numbers).collect()),
        serde_json::Value::Object(members) => serde_json::Value::Object(members.into_iter().map(|(key, item)| (key, numbers(item))).collect()),
        other => other,
    }
}

/// 🔮️ The third-party `zip` reader opens the archive and `serde_json` reads the JSON backup.
#[test]
fn backups_are_read_by_third_party_readers() {
    use std::io::Read;
    let subject: FormsSnapshot = semio_framework_pack_json::from_json_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🔬️contract/💾️persistence/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let (_, bytes) = downloaded(&subject, "zip", true);
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("the zip crate opens the archive");
    let mut member = String::new();
    archive.by_name(&semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::document_archive_member::<FormsSnapshot>()).expect("dsl member").read_to_string(&mut member).expect("utf-8");
    assert_eq!(forms_dsl::parse_dsl(&member).unwrap(), subject);
    let (_, bytes) = downloaded(&subject, "json", true);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🔬️contract/💾️persistence/🔣️.json")).unwrap();
    assert_eq!(json["responses"], fixture["responses"]);
    assert_eq!(numbers(json["definition"].clone()), numbers(fixture["definition"].clone()));
}
