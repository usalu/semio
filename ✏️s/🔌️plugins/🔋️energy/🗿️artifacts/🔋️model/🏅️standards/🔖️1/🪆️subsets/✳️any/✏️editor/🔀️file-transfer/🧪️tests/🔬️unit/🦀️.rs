use super::*;
use crate::editor_commands::{localized, MODEL_EXPORT_FORMATS, RESULT_EXPORT_FORMATS};
use crate::editor_impl::natural_file::decode;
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
fn every_lossless_format_opens_as_the_same_model() {
    let original = bestest();
    for (format, ..) in MODEL_EXPORT_FORMATS.iter().filter(|(format, ..)| matches!(*format, "json" | "txt" | "zip")) {
        let (_, bytes) = download(&export_model(&original, "case 600", format, Some(Locale::En)).unwrap());
        let (back, notice) = decode(&bytes).unwrap();
        assert!(notice.is_none(), "{format}: {notice:?}");
        assert_eq!(semio_framework_pack_json::to_json_string(&back), semio_framework_pack_json::to_json_string(&original), "{format}");
    }
}

#[test]
fn the_energyplus_formats_open_and_are_readable_by_third_party_readers() {
    let original = bestest();
    let zones = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&original)).unwrap()["model"]["zones"].as_array().unwrap().len();
    let (_, bytes) = download(&export_model(&original, "case 600", "epjson", None).unwrap());
    let tree: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(tree["Zone"].as_object().unwrap().len(), zones);
    assert!(decode(&bytes).is_ok());
    let (_, bytes) = download(&export_model(&original, "case 600", "idf", None).unwrap());
    assert!(String::from_utf8(bytes.clone()).unwrap().contains("Version,"));
    assert!(decode(&bytes).is_ok());
}

#[test]
fn a_zip_export_is_a_zip_archive_to_a_third_party_reader() {
    let (name, bytes) = download(&export_model(&bestest(), "case 600", "zip", None).unwrap());
    assert!(name.ends_with(".zip"));
    assert!(::zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap().len() > 0);
}

#[test]
fn a_refusal_is_told_in_one_language_and_has_a_declared_notice() {
    let fault = export_results::<semio_framework_tool_run::payload_stream::ToolRunPayloadView<'static>>(None, &|_| String::new(), "m", "csv", None).unwrap_err();
    assert_eq!(fault.message, "energy.export.no-run");
    assert_eq!(localized(fault.clone(), Some(Locale::De)).message, "Es gibt noch keine Simulationsergebnisse. Zuerst die Simulation ausführen.");
    assert_eq!(localized(fault.clone(), Some(Locale::En)).message, "There are no simulation results yet. Run the simulation first.");
    let unknown = export_model(&bestest(), "m", "pdf", Some(Locale::En)).unwrap_err();
    for code in [fault.code.0.as_str(), unknown.code.0.as_str(), "energy.export.not-utf8", "energy.export.model", "energy.export.refused"] {
        assert!(crate::editor_impl::natural_file::fault_notices().iter().any(|(declared, _)| *declared == code), "{code}");
    }
}
