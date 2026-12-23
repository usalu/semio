use super::*;
use crate::editor_commands::{MODEL_EXPORT_FORMATS, RESULT_EXPORT_FORMATS};
use semio_plugin::kernel::media_export_bytes;

const ADDRESS_MODEL: &str = "600";

fn bestest() -> EnergyModelSnapshot {
    let model: crate::model::Model = semio_framework_pack_json::from_json_str(&semio_s_plugin_energy_engine_bestest::model_json(ADDRESS_MODEL).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    EnergyModelSnapshot::from_model(&model).unwrap()
}

fn download(effects: &[Effect]) -> (String, Vec<u8>) {
    let Some(Effect::DownloadMediaExport { filename, data, encoding, .. }) = effects.first() else { panic!("no download: {effects:?}") };
    (filename.clone(), media_export_bytes(data, encoding.as_deref()).expect("the shell decodes the download"))
}

#[test]
fn every_offered_format_is_a_declared_export_kind_and_every_declared_kind_is_offered() {
    let offered: std::collections::BTreeSet<&str> = MODEL_EXPORT_FORMATS.iter().chain(RESULT_EXPORT_FORMATS).map(|(_, kind, _)| *kind).collect();
    let declared: std::collections::BTreeSet<&str> = crate::snapshot::ENERGY_MODEL_EXPORT_STDIO_KINDS.iter().copied().collect();
    assert_eq!(offered, declared);
}

#[test]
fn every_lossless_format_comes_back_as_the_same_model_through_the_import_command() {
    let original = bestest();
    for (format, ..) in MODEL_EXPORT_FORMATS.iter().filter(|(format, ..)| matches!(*format, "json" | "txt" | "zip")) {
        let (name, bytes) = download(&export_model(&original, "case 600", format).unwrap());
        let (back, notes) = read_model(&name, &bytes).unwrap();
        assert!(notes.is_empty(), "{format}: {notes:?}");
        assert_eq!(semio_framework_pack_json::to_json_string(&back), semio_framework_pack_json::to_json_string(&original), "{format}");
    }
}

#[test]
fn the_energyplus_formats_come_back_and_are_readable_by_third_party_readers() {
    let original = bestest();
    let zones = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&original)).unwrap()["model"]["zones"].as_array().unwrap().len();
    let (name, bytes) = download(&export_model(&original, "case 600", "epjson").unwrap());
    let tree: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(tree["Zone"].as_object().unwrap().len(), zones);
    assert!(read_model(&name, &bytes).is_ok());
    let (name, bytes) = download(&export_model(&original, "case 600", "idf").unwrap());
    assert!(String::from_utf8(bytes.clone()).unwrap().contains("Version,"));
    assert!(read_model(&name, &bytes).is_ok());
}

#[test]
fn a_zip_export_is_a_zip_archive_to_a_third_party_reader() {
    let (name, bytes) = download(&export_model(&bestest(), "case 600", "zip").unwrap());
    assert!(name.ends_with(".zip"));
    assert!(::zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap().len() > 0);
}

#[test]
fn a_data_url_import_loads_a_whole_document() {
    let (name, bytes) = download(&export_model(&bestest(), "case 600", "json").unwrap());
    let payload = format!("data:application/json;base64,{}", semio_framework_io_base64::base64_standard_encode(&bytes));
    let effects = import_model(&payload, &name).unwrap();
    assert!(matches!(effects.first(), Some(Effect::LoadDocument { .. })), "{effects:?}");
}

#[test]
fn files_that_are_no_model_are_refused_in_both_languages() {
    for name in ["weather.epw", "house.ifc", "note.pdf"] {
        let fault = read_model(name, b"x").unwrap_err();
        let text = format!("{fault:?}");
        assert!(text.contains(" / "), "{name}: {text}");
    }
    let fault = export_results::<semio_framework_tool_run::payload_stream::ToolRunPayloadView<'static>>(None, &|_| String::new(), "m", "csv").unwrap_err();
    assert!(format!("{fault:?}").contains("Zuerst die Simulation"));
}
