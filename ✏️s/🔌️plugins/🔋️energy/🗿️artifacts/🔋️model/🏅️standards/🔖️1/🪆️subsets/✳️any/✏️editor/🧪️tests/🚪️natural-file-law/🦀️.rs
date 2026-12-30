//! 🚪️ Natural file formats through the public Energy editor contract.
use semio_plugin::ArtifactEditor;
use semio_s_artifact_energy_model_editor::{create_energy_model_editor, EnergyModelEditor};

#[test]
fn natural_idf_file_opens_in_the_energy_editor_and_saves_back_identically() {
    let model_json = include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/🔋️model.json");
    let idf = semio_s_artifact_energy_model_export::idf::idf_from_model_json(model_json).expect("the BESTEST 600 model exports to IDF");
    let codec = <EnergyModelEditor as ArtifactEditor>::natural_file_codec().expect("the energy editor declares the IDF representation");
    assert_eq!((codec.format_kind, codec.extension), ("s.stdio.idf@25.2", ".idf"));
    let opened = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(idf.as_bytes()).expect("a real IDF opens");
    let saved = <EnergyModelEditor as ArtifactEditor>::encode_natural_file(&opened).expect("save");
    assert_eq!(String::from_utf8(saved).expect("IDF is text"), idf);
}

#[test]
fn natural_idf_file_with_diagnostics_is_refused_with_the_diagnostic_named() {
    let error = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(b"Version,25.2;UnknownObject,Named;").expect_err("an unsupported object is not dropped silently");
    assert!(error.to_string().contains("UnknownObject"), "{error}");
    let error = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(&[0xff, 0xfe]).expect_err("binary is refused");
    assert!(error.to_string().contains("UTF-8"), "{error}");
}

#[test]
fn open_file_offers_epjson_and_gbxml_beside_idf() {
    let definition = create_energy_model_editor();
    let open = definition.commands.iter().find(|command| command.id == "openArtifactFile").expect("the Open File command");
    let further = open.args.iter().find(|argument| argument.id == "openExtensions").and_then(|argument| argument.default.as_ref()).and_then(semio_framework_value::DslValue::as_str);
    assert_eq!(further, Some(".epjson,.gbxml,.xml,.json,.txt,.energy,.zip"));
}

#[test]
fn natural_epjson_and_gbxml_files_open_and_a_generic_xml_file_is_refused_whole() {
    let model_json = include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/🔋️model.json");
    let epjson = semio_s_artifact_energy_model_export::epjson::epjson_from_model_json(model_json).expect("epJSON");
    <EnergyModelEditor as ArtifactEditor>::decode_natural_file(epjson.as_bytes()).expect("an epJSON file opens");
    let gbxml = include_str!("../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/imperial-two-rooms.xml");
    <EnergyModelEditor as ArtifactEditor>::decode_natural_file(gbxml.as_bytes()).expect("a gbXML file opens");
    let error = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(b"<?xml version=\"1.0\"?><project><name>x</name></project>").expect_err("another XML format is refused");
    assert!(error.to_string().contains("energy.import.not-gbxml"), "{error}");
}

