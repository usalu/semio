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

#[test]
fn opening_warnings_stay_visible_after_other_import_notices() {
    use semio_s_artifact_energy_model_editor::file_transfer::natural_file::{self, OPENING_REPORT_CODE};
    use semio_s_artifact_energy_model_export::report::notice;
    let law: serde_json::Value = serde_json::from_str(include_str!("opening-receipt.json")).unwrap();
    let mut reports = Vec::new();
    for _ in 0..law["ordinaryCount"].as_u64().unwrap() {
        reports.push(notice("gbxml.element.ignored", "Material", &law["ordinaryName"].as_str().unwrap().repeat(40), "ignored", "ignoriert"));
    }
    reports.push(notice(law["approximationCode"].as_str().unwrap(), "Opening", law["approximationName"].as_str().unwrap(), "converted", "umgewandelt"));
    let converted = &law["convertedDoor"];
    reports.push(notice(converted["code"].as_str().unwrap(), "Opening", converted["name"].as_str().unwrap(), "imported as a window", "als Fenster importiert"));
    let opening = law["openingName"].as_str().unwrap();
    reports.push(notice(law["openingCode"].as_str().unwrap(), "Opening", opening, "skipped", "übersprungen"));
    let receipt = natural_file::report_notice(&reports).unwrap();
    let param = |name: &str| receipt.params.iter().find(|(key, _)| key == name).unwrap().1.as_str();
    assert_eq!(receipt.code, OPENING_REPORT_CODE);
    assert_eq!(param("count").parse::<u64>().unwrap(), law["warningCount"].as_u64().unwrap());
    assert_eq!(param("openingCount").parse::<u64>().unwrap(), law["openingCount"].as_u64().unwrap());
    assert_eq!(param("omissionCount").parse::<u64>().unwrap(), law["omissionCount"].as_u64().unwrap());
    assert_eq!(param("doorConversionCount").parse::<u64>().unwrap(), law["doorConversionCount"].as_u64().unwrap());
    for (locale, effect) in [("en", "skipped"), ("de", "übersprungen")] {
        let detail = param(&format!("objects.{locale}"));
        assert!(detail.starts_with(&format!("Opening \"{opening}\": {effect}")));
        assert!(detail.contains(converted["name"].as_str().unwrap()));
        assert!(detail.len() <= semio_plugin::NaturalFileNotice::MAXIMUM_VALUE_BYTES);
    }

    let xml = include_str!("../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/imperial-two-rooms.xml");
    let mut stream = natural_file::stream();
    for chunk in xml.as_bytes().chunks(53) {
        stream.push(chunk).unwrap();
    }
    assert!(stream.finish().unwrap().is_some());
    let receipt = stream.take_notice().unwrap();
    assert_eq!(receipt.code, OPENING_REPORT_CODE);
    assert!(receipt.params.iter().any(|(key, value)| key == "omissionCount" && value == "0"));
    assert!(receipt.params.iter().any(|(key, value)| key == "doorConversionCount" && value == "0"));
    assert!(receipt.params.iter().any(|(key, value)| key == "objects.en" && value.starts_with("Opening \"East door\":")));

    let field = |key| converted[key].as_str().unwrap();
    let xml = xml.replacen(
        &format!(r#"<Opening id="{}" openingType="{}" windowTypeIdRef="{}"><Name>{}</Name>"#, field("id"), field("originalKind"), field("windowType"), field("originalName")),
        &format!(r#"<Opening id="{}" openingType="{}" windowTypeIdRef="{}"><Name>{}</Name>"#, field("id"), field("kind"), field("windowType"), field("name")), 1);
    let mut stream = natural_file::stream();
    stream.push(xml.as_bytes()).unwrap();
    let snapshot = stream.finish().unwrap().unwrap();
    let receipt = stream.take_notice().unwrap();
    assert_eq!(receipt.code, OPENING_REPORT_CODE);
    assert!(receipt.params.iter().any(|(key, value)| key == "doorConversionCount" && value == "1"));
    assert!(receipt.params.iter().any(|(key, value)| key == "omissionCount" && value == "0"));
    assert!(receipt.params.iter().any(|(key, value)| key == "objects.en" && value.starts_with(&format!("Opening \"{}\":", field("name")))));
    let json: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot)).unwrap();
    let model = &json["model"];
    assert!(model["fenestrations"].as_array().unwrap().iter().any(|opening| opening["name"].as_str() == Some(field("name"))));
    assert!(!model["doors"].as_array().unwrap().iter().any(|opening| opening["name"].as_str() == Some(field("name"))));
}


#[test]
fn explicit_native_envelope_is_not_reclassified_as_epjson() {
    let model: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/🔋️model.json")).unwrap();
    let cases: serde_json::Value = serde_json::from_str(include_str!("native-envelope.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let mut document = serde_json::json!({"schema":case["schema"], "model":model, "referencedModel":null, "weatherLink":null, "portableWeather":null});
        let fields = document.as_object_mut().unwrap();
        for field in case["omit"].as_array().unwrap() {
            fields.remove(field.as_str().unwrap());
        }
        if case["building"].as_bool().unwrap() {
            fields.insert("Building".into(), serde_json::json!({"Unrelated building":{}}));
        }
        let bytes = serde_json::to_vec(&document).unwrap();
        let allowed = case["valid"].as_bool().unwrap();
        let direct = semio_s_artifact_energy_model_import::json::deserialize_bytes(&bytes);
        let selected = semio_s_artifact_energy_model_import::any::deserialize_json(&bytes);
        let opened = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(&bytes);
        assert_eq!((direct.is_ok(), selected.is_ok(), opened.is_ok()), (allowed, allowed, allowed), "{id}");
        if let Some(notice) = case["notice"].as_str() {
            let error = opened.expect_err(id);
            assert!(error.to_string().contains(notice), "{id}: {error}");
        }
    }
}

#[test]
fn the_natural_file_routes_name_skipped_epjson_and_idf_doors() {
    use semio_s_artifact_energy_model_editor::file_transfer::natural_file::{self, OPENING_REPORT_CODE};
    let law: serde_json::Value = serde_json::from_str(include_str!("opening-receipt.json")).unwrap();
    let law = &law["energyPlus"];
    let field = |key: &str| law[key].as_str().unwrap();
    let omitted = field("omittedName");
    let missing = field("missingConstruction");
    let baseline_epjson = include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/⚡️model.epJSON");
    let mut document: serde_json::Value = serde_json::from_str(baseline_epjson).unwrap();
    let openings = document["FenestrationSurface:Detailed"].as_object_mut().unwrap();
    let mut door = openings[field("epjsonOpening")].clone();
    assert_eq!(door["building_surface_name"].as_str(), Some(field("epjsonHost")));
    door["surface_type"] = "Door".into();
    door["construction_name"] = missing.into();
    openings.insert(omitted.to_owned(), door);
    let epjson = serde_json::to_string(&document).unwrap();
    let baseline_idf = include_str!("../../../🚪️io/📤️export/⚡️idf/🧪️tests/1ZoneUncontrolled.idf");
    let host = field("idfHost");
    let coordinates = law["ring"].as_array().unwrap().iter().flat_map(|point| point.as_array().unwrap()).map(ToString::to_string).collect::<Vec<_>>().join(",");
    let idf = format!("{baseline_idf}\nFenestrationSurface:Detailed,{omitted},Door,{missing},{host},,0.5,,1,4,{coordinates};\n");
    for (input, retained) in [(&epjson, field("epjsonOpening")), (&idf, host)] {
        let (snapshot, notice) = natural_file::decode(input.as_bytes()).expect("supported building");
        let text = semio_framework_pack_json::to_json_string(&snapshot);
        assert!(text.contains(retained), "supported geometry remains");
        assert!(!text.contains(omitted), "unsupported door stays out of the model");
        let receipt = notice.expect("opening loss is disclosed");
        assert_eq!(receipt.code, OPENING_REPORT_CODE);
        let param = |name| receipt.params.iter().find(|(key, _)| key == name).unwrap().1.as_str();
        assert_eq!(param("omissionCount"), "1");
        assert!(param("objects.en").starts_with(&format!("FenestrationSurface:Detailed \"{omitted}\": skipped")));
        assert!(param("objects.de").starts_with(&format!("FenestrationSurface:Detailed \"{omitted}\": übersprungen")));
    }
}

#[test]
fn epjson_counts_only_glazed_doors_that_become_windows() {
    use semio_s_artifact_energy_model_editor::file_transfer::natural_file::{self, OPENING_REPORT_CODE};
    let law: serde_json::Value = serde_json::from_str(include_str!("opening-receipt.json")).unwrap();
    let law = &law["energyPlus"];
    let name = law["epjsonOpening"].as_str().unwrap();
    let baseline = include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/⚡️model.epJSON");
    let mut document: serde_json::Value = serde_json::from_str(baseline).unwrap();
    document["FenestrationSurface:Detailed"][name]["surface_type"] = law["epjsonGlassDoorKind"].clone();
    let (layered, notice) = natural_file::decode(&serde_json::to_vec(&document).unwrap()).unwrap();
    let layered: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&layered)).unwrap();
    assert!(layered["model"]["doors"].as_array().unwrap().iter().any(|door| door["name"].as_str() == Some(name)));
    assert!(notice.as_ref().and_then(|notice| notice.params.iter().find(|(key, _)| key == "doorConversionCount")).is_none_or(|(_, value)| value == "0"));

    let simple = law["epjsonSimpleConstruction"].as_str().unwrap();
    document["Construction"][simple] = serde_json::json!({"outside_layer": law["epjsonSimpleGlazing"]});
    document["FenestrationSurface:Detailed"][name]["construction_name"] = law["epjsonSimpleConstruction"].clone();
    let mut missing = document.clone();
    missing["FenestrationSurface:Detailed"][name]["construction_name"] = law["missingConstruction"].clone();
    for (model, conversions, omissions, reason) in [(document, "1", "0", "imported as a window"), (missing, "0", "1", "skipped")] {
        let bytes = serde_json::to_vec(&model).unwrap();
        let (_, notice) = natural_file::decode(&bytes).unwrap();
        let receipt = notice.unwrap();
        assert_eq!(receipt.code, OPENING_REPORT_CODE);
        let param = |name| receipt.params.iter().find(|(key, _)| key == name).unwrap().1.as_str();
        assert_eq!(param("omissionCount"), omissions);
        assert_eq!(param("doorConversionCount"), conversions);
        assert!(param("objects.en").starts_with(&format!("FenestrationSurface:Detailed \"{name}\": {reason}")));
    }
}


#[test]
fn json_refusal_preserves_its_route_and_bilingual_notice() {
    use semio_s_artifact_energy_model_editor::file_transfer::natural_file;
    use semio_s_artifact_energy_model_import::any::ImportError;
    let law: serde_json::Value = serde_json::from_str(include_str!("native-json-refusal.json")).unwrap();
    let notices = natural_file::fault_notices();
    for row in law["cases"].as_array().unwrap() {
        let title = row["id"].as_str().unwrap();
        let code = row["code"].as_str().unwrap();
        let text = row["text"].as_str().unwrap().as_bytes();
        let direct = semio_s_artifact_energy_model_import::any::deserialize_bytes(text).expect_err(title);
        match code {
            "energy.import.malformed-json" => assert!(matches!(direct, ImportError::MalformedJson(_)), "{title}: {direct}"),
            "energy.import.invalid-json-model" => assert!(matches!(direct, ImportError::InvalidJsonModel(_)), "{title}: {direct}"),
            _ => assert!(matches!(direct, ImportError::NotEnergyJson), "{title}: {direct}"),
        }
        let mut stream = natural_file::stream();
        for chunk in text.chunks(7) { stream.push(chunk).unwrap(); }
        assert!(stream.finish().unwrap_err().to_string().contains(code), "{title}");
        assert_eq!(stream.take_notice().unwrap().code, code, "{title}");
        assert!(notices.iter().any(|(registered, _)| *registered == code), "{title}");
    }
}

#[test]
fn airflow_loss_remains_visible_after_ordinary_import_notices() {
    use semio_s_artifact_energy_model_editor::file_transfer::natural_file::{REPORT_CODE, report_notice};
    use semio_s_artifact_energy_model_export::report::notice;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("airflow-receipt.json")).unwrap();
    let value = |key| fixture[key].as_str().unwrap();
    let mut reports = (0..fixture["ordinaryCount"].as_u64().unwrap())
        .map(|index| notice(value("ordinaryCode"), value("ordinaryKind"), &format!("{} {index}", value("ordinaryName")), "approximated", "angenähert"))
        .collect::<Vec<_>>();
    reports.push(notice("epjson.infiltration.method-unsupported", value("infiltrationKind"), value("wallName"), value("wallMethod"), value("wallMethod")));
    reports.push(notice("epjson.infiltration.invalid-rate", value("infiltrationKind"), value("invalidName"), fixture["invalidReason"]["en"].as_str().unwrap(), fixture["invalidReason"]["de"].as_str().unwrap()));
    let receipt = report_notice(&reports).unwrap();
    assert_eq!(receipt.code, REPORT_CODE);
    for locale in ["en", "de"] {
        let detail = receipt.params.iter().find(|(key, _)| key == &format!("objects.{locale}")).unwrap().1.as_str();
        assert!(detail.starts_with(&format!("{} \"{}\": {}", value("infiltrationKind"), value("wallName"), value("wallMethod"))));
        assert!(detail.contains(value("invalidName")));
        assert!(detail.contains(fixture["invalidReason"][locale].as_str().unwrap()));
        assert!(detail.contains(value("ordinaryName")));
        assert!(detail.len() <= semio_plugin::NaturalFileNotice::MAXIMUM_VALUE_BYTES);
    }
}

#[test]
fn energyplus_routes_keep_requested_cadences_and_specific_keys() {
    use semio_s_artifact_energy_model_editor::file_transfer::natural_file;
    use semio_s_artifact_energy_model_export::{epjson::epjson_from_model_json, idf::idf_from_model_json};
    let raw = include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/🔋️model.json");
    let mut model: serde_json::Value = serde_json::from_str(raw).unwrap();
    let law: serde_json::Value = serde_json::from_str(include_str!("output-cadence.json")).unwrap();
    let requests = law["requests"].as_array().unwrap();
    model["output_variables"] = serde_json::Value::Array(requests.iter().map(|row| serde_json::json!({
        "name": row["name"], "key": row["key"], "reporting_frequency": row["reporting_frequency"],
    })).collect());
    let model = model.to_string();
    for rendered in [epjson_from_model_json(&model).unwrap(), idf_from_model_json(&model).unwrap()] {
        let (snapshot, _) = natural_file::decode(rendered.as_bytes()).unwrap();
        let recovered: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot)).unwrap();
        let stored = recovered["model"]["output_variables"].as_array().unwrap();
        assert_eq!(stored.len(), requests.iter().filter(|row| row["authored"] == true).count());
        for row in requests {
            let key = if row["key"] == "*" { serde_json::json!("") } else { row["key"].clone() };
            let found = stored.iter().any(|entry| entry["name"] == row["name"] && entry["key"] == key &&
                entry["reporting_frequency"] == row["reporting_frequency"]);
            assert_eq!(found, row["authored"].as_bool().unwrap(), "{row}");
        }
    }
}

#[test]
fn energyplus_output_cadences_accept_documented_spelling_and_report_unknown_values() {
    use semio_s_artifact_energy_model_editor::file_transfer::natural_file;
    use semio_s_artifact_energy_model_export::idf::idf_from_model_json;
    let model = include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/🔋️model.json");
    let idf = idf_from_model_json(model).unwrap();
    let epjson = include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/⚡️model.epJSON");
    let mut epjson: serde_json::Value = serde_json::from_str(epjson).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("output-cadence.json")).unwrap();
    for row in fixture["spellings"].as_array().unwrap() {
        let wire = row["wire"].as_str().unwrap();
        epjson["Output:Variable"]["Cadence probe"] = serde_json::json!({
            "key_value":"Zone", "variable_name":"Zone Mean Air Temperature", "reporting_frequency":wire,
        });
        let file = format!("{idf}\nOutput:Variable,Zone,Zone Mean Air Temperature,{wire};\n");
        for document in [epjson.to_string(), file] {
            let (snapshot, notice) = natural_file::decode(document.as_bytes()).unwrap();
            let recovered: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot)).unwrap();
            let stored = recovered["model"]["output_variables"].as_array().unwrap();
            let selected = stored.iter().find(|row| row["name"] == "Zone Mean Air Temperature" && row["key"] == "Zone");
            assert_eq!(selected.map(|row| row["reporting_frequency"].clone()).unwrap_or_default(), row["native"], "{wire}");
            if row["native"].is_null() {
                let report = notice.unwrap();
                assert!(report.params.iter().any(|(key, value)| key == "objects.en" && value.contains("the reporting frequency is unsupported")));
                assert!(report.params.iter().any(|(key, value)| key == "objects.de" && value.contains("Die Ausgabehäufigkeit wird nicht unterstützt")));
            }
        }
    }
}
