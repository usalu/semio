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


#[test]
fn natural_gbxml_recognizes_the_qualified_root_and_refuses_foreign_xml() {
    let xml = include_str!("../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/imperial-two-rooms.xml");
    let plain = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(xml.as_bytes()).expect("unprefixed");
    let prefixed = xml.replace("<gbXML ", "<gb:gbXML xmlns:gb=\"http://www.gbxml.org/schema\" ").replace("</gbXML>", "</gb:gbXML>");
    let qualified = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(prefixed.as_bytes()).expect("namespace-qualified");
    assert_eq!(<EnergyModelEditor as ArtifactEditor>::encode_natural_file(&plain).unwrap(),
        <EnergyModelEditor as ArtifactEditor>::encode_natural_file(&qualified).unwrap());
    for foreign in ["<project><gbXML/></project>", "<gbXML xmlns=\"urn:foreign\"/>", "<!--<gbXML>--><project/>"] {
        let error = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(foreign.as_bytes()).expect_err(foreign);
        assert!(error.to_string().contains("energy.import.not-gbxml"), "{error}");
    }
}

#[test]
fn utf16_gbxml_opens_the_same_building_in_both_byte_orders() {
    fn encoded(text: &str, little: bool, bom: bool) -> Vec<u8> {
        let units = bom.then_some(0xfeff).into_iter().chain(text.encode_utf16());
        units.flat_map(|unit| if little { unit.to_le_bytes() } else { unit.to_be_bytes() }).collect()
    }

    let xml = include_str!("../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/imperial-two-rooms.xml")
        .replace("Two rooms", "Räum 🌿");
    let plain = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(xml.as_bytes()).expect("UTF-8");
    let saved = semio_framework_pack_json::to_json_string(&plain);
    let parsed = semio_framework_pack_json::parse(&saved, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(parsed.get("model").and_then(|model| model.get("name")).and_then(semio_framework_pack_json::Value::as_str), Some("Räum 🌿"));
    for (little, bom, encoding) in [(true, true, "UTF-16"), (false, true, "UTF-16"), (true, false, "UTF-16LE"), (false, false, "UTF-16BE")] {
        let bytes = encoded(&xml.replace("UTF-8", encoding), little, bom);
        let opened = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(&bytes).expect(encoding);
        assert_eq!(semio_framework_pack_json::to_json_string(&opened), saved, "{encoding} LE={little} BOM={bom}");
    }

    let foreign = encoded("<?xml version=\"1.0\" encoding=\"UTF-16\"?><project><unclosed", false, true);
    let error = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(&foreign).expect_err("foreign root");
    assert!(error.to_string().contains("energy.import.not-gbxml"), "{error}");
    let conflicting = encoded(&xml.replace("UTF-8", "UTF-16BE"), true, true);
    assert!(<EnergyModelEditor as ArtifactEditor>::decode_natural_file(&conflicting).is_err());
    let mut malformed = encoded(&xml.replace("UTF-8", "UTF-16"), true, true);
    malformed.push(0);
    assert!(<EnergyModelEditor as ArtifactEditor>::decode_natural_file(&malformed).is_err());
}

#[test]
fn native_json_routes_preserve_values_and_reject_duplicate_members() {
    use semio_framework_pack_json::{JsonMemberPolicy, Value, parse, to_json_string};
    let baseline = include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/🔋️model.json");
    let cases = parse(include_str!("native-json-route.json"), JsonMemberPolicy::Reject).unwrap();
    for row in cases.as_array().unwrap() {
        let field = |key| row.get(key).and_then(Value::as_str).unwrap();
        let label = field("label");
        let model = baseline.replacen(r#""name":"BESTEST 600""#, field("nameMember"), 1)
            .replacen(r#""north_axis_deg":0.0"#, &format!(r#""north_axis_deg":{}"#, field("axis")), 1);
        let document = format!(r#"{}{{"schema":"energy.model","model":{model},"referencedModel":null,"weatherLink":null,"portableWeather":null}}{}"#, field("prefix"), field("suffix"));
        let direct = semio_s_artifact_energy_model_import::json::deserialize_bytes(document.as_bytes());
        let selected = semio_s_artifact_energy_model_import::any::deserialize_json(document.as_bytes());
        let opened = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(document.as_bytes());
        if let Some(name) = row.get("expectedName").and_then(Value::as_str) {
            let exact = to_json_string(&opened.expect(label));
            assert_eq!(to_json_string(&direct.expect(label)), exact, "{label}");
            assert_eq!(to_json_string(&selected.expect(label).value), exact, "{label}");
            let decoded = parse(&exact, JsonMemberPolicy::Reject).unwrap();
            let model = decoded.get("model").unwrap();
            assert_eq!(model.get("name").and_then(Value::as_str), Some(name), "{label}");
            let north = model.get("site").and_then(|site| site.get("north_axis_deg")).and_then(Value::as_f64);
            assert_eq!(north, row.get("expectedNorth").and_then(Value::as_f64), "{label}");
        } else {
            assert!(direct.is_err() && selected.is_err() && opened.is_err(), "{label}");
        }
    }
}
