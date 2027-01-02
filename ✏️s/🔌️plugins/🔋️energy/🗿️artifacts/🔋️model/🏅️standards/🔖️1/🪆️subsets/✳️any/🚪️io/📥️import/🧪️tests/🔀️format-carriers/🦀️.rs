//! 🔀️ Public EnergyPlus IDF and native text carrier import laws.

use semio_s_artifact_energy_model_export as export;
use semio_s_artifact_energy_model_import::{any::ImportError, idf::{deserialize_bytes, model_json_from_idf, IdfImportError}, txt};
use semio_s_plugin_energy_engine_bestest as bestest;

#[test]
fn refusals_carry_a_code_and_both_languages() {
    let error = IdfImportError::Malformed("no Building object".into());
    assert_eq!(error.code(), "energy.idf.malformed");
    assert!(error.message_en().contains("IDF: no Building object"));
    assert!(error.message_de().contains("IDF: ungültige Eingabe: no Building object"));
    assert!(error.to_string().starts_with("[energy.idf.malformed] "));
    assert!(matches!(deserialize_bytes(&[0xff]), Err(IdfImportError::NotUtf8(_))));
}

#[test]
fn native_model_idf_roundtrip_retains_exported_semantics() {
    let source = bestest::model_json("600").unwrap();
    let idf = export::idf::idf_from_model_json(&source).unwrap();
    let (model, notices) = model_json_from_idf(&idf).unwrap();
    assert_eq!(notices, "[]");
    assert_eq!(export::idf::idf_from_model_json(&model).unwrap(), idf);
}

#[test]
fn an_unsupported_object_is_skipped_and_named() {
    let source = bestest::model_json("600").unwrap();
    let idf = format!("{}\nBoiler:HotWater,Main Boiler,NaturalGas;\n", export::idf::idf_from_model_json(&source).unwrap());
    let imported = deserialize_bytes(idf.as_bytes()).unwrap();
    assert_eq!(imported.notices.iter().map(export::report::object_of).collect::<Vec<_>>(), vec![("Boiler:HotWater", "Main Boiler")]);
}

#[test]
fn text_carrier_imports_energyplus_idf() {
    let source = bestest::model_json("600").unwrap();
    let idf = export::idf::idf_from_model_json(&source).unwrap();
    let snapshot = txt::deserialize_bytes(idf.as_bytes()).unwrap().value;
    assert_eq!(export::idf::serialize(&snapshot).unwrap(), idf);
}

#[test]
fn text_carrier_keeps_idf_discovered_after_an_unknown_first_record() {
    let baseline = bestest::model_json("600").unwrap();
    let authored = export::idf::idf_from_model_json(&baseline).unwrap();
    let unknown = "FutureObject,Authored name;";
    let first = txt::deserialize_bytes(authored.as_bytes()).unwrap();
    let later = txt::deserialize_bytes(format!("{unknown}\n{authored}").as_bytes()).unwrap();
    assert_eq!(export::idf::serialize(&first.value).unwrap(), export::idf::serialize(&later.value).unwrap());
    assert_eq!(later.notices[0].code.as_str(), "idf.object.unknown-type");
    assert_eq!(export::report::object_of(&later.notices[0]), ("FutureObject", "Authored name"));
    assert!(matches!(txt::deserialize_bytes(b"Zone,unfinished"), Err(ImportError::Idf(_))));
    assert!(matches!(txt::deserialize_bytes(b"FutureObject,unfinished"), Err(ImportError::Text(_))));
}

#[test]
fn text_carrier_names_the_skipped_object_of_a_refused_idf() {
    let error = txt::deserialize_bytes(b"Version,25.2;UnknownObject,Named;").unwrap_err();
    assert!(error.to_string().contains("UnknownObject \"Named\""), "{error}");
}
