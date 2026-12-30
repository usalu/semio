//! 🧪️ Shared representation and source selection.
use super::*;

#[test]
fn shared_export_selects_authored_representation_and_preserves_original() {
    let source = super::probe_tests::file_url(false);
    let row = |id: &str, mesh_url: Option<String>| semio_s_plugin_block::BlockRepresentation {
        id: id.into(), name: id.into(), mesh_url, tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new(),
    };
    let rows = [row("first", None), row("second", Some(source))];
    for target in [Target::Unique, Target::Exact("second")] {
        let Publication::Inline(effects) = export(&rows, target, "en").unwrap() else { panic!("expected original"); };
        let [Effect::DownloadMediaExport { filename, data, encoding, .. }] = effects.as_slice() else { panic!("expected source download"); };
        assert_eq!(filename, "Panel.sbrep");
        let actual = if encoding.as_deref() == Some("base64") { semio_framework_io_base64::base64_standard_decode(data).unwrap() } else { data.as_bytes().to_vec() };
        let expected = semio_s_plugin_block_hubs::brep::encode_source_carrier("Panel", semio_s_plugin_block_hubs::brep::Unit::Millimetre, semio_s_plugin_block_hubs::brep::Frame::ZUp, &[1, 2, 3]).unwrap();
        assert_eq!(actual, expected);
    }
    let Publication::Refused(message) = export(&rows, Target::Exact("missing"), "").unwrap() else { panic!("expected missing target"); };
    assert_eq!(message, "block.brep.representation-missing");
    assert!(matches!(export(&rows, Target::Choose, "").unwrap(), Publication::Refused(_)));
}

#[test]
fn shared_inline_export_distinguishes_carriers_with_the_same_source_id() {
    use semio_s_plugin_block_hubs::brep::{encode_source_carrier, Frame, Unit};
    let law: serde_json::Value = serde_json::from_str(include_str!("🧭️target/🔣️scan.json")).unwrap();
    let fixture = &law["mixedOriginals"]; let source_id = fixture["sourceId"].as_str().unwrap();
    let carriers: Vec<Vec<u8>> = fixture["rows"].as_array().unwrap().iter().map(|row| {
        let pack: Vec<u8> = row["pack"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
        encode_source_carrier(source_id, Unit::Millimetre, Frame::ZUp, &pack).unwrap()
    }).collect();
    let rows: Vec<semio_s_plugin_block::BlockRepresentation> = fixture["rows"].as_array().unwrap().iter().zip(&carriers).map(|(row, carrier)| {
        let id = row["id"].as_str().unwrap();
        semio_s_plugin_block::BlockRepresentation { id: id.into(), name: id.into(), mesh_url: Some(super::probe_tests::file_url_with_carrier(carrier)), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }
    }).collect();
    assert!(matches!(export(&rows, Target::Unique, "").unwrap(), Publication::Refused(message) if message == "block.brep.choose-representation"));
    for (row, expected) in rows.iter().zip(&carriers) {
        let Publication::Inline(effects) = export(&rows, Target::Exact(&row.id), "en").unwrap() else { panic!("expected selected original"); };
        let [Effect::DownloadMediaExport { data, encoding, .. }] = effects.as_slice() else { panic!("expected download"); };
        let actual = if encoding.as_deref() == Some("base64") { semio_framework_io_base64::base64_standard_decode(data).unwrap() } else { data.as_bytes().to_vec() };
        assert_eq!(&actual, expected);
    }
}

#[test]
fn shared_refusal_codes_and_translations_match_the_neutral_fixture() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧭️target/🔣️scan.json")).unwrap();
    for row in law["refusals"].as_array().unwrap() {
        let (reason, target) = match row["reason"].as_str().unwrap() {
            "choose" => (Resolution::Choose, Target::Unique),
            "damaged" => (Resolution::Damaged, Target::Unique),
            "missing" => (Resolution::MissingTarget, Target::Exact("x")),
            "selectedAbsent" => (Resolution::NoSource, Target::Exact("x")),
            "absent" => (Resolution::NoSource, Target::Unique),
            _ => panic!("unknown refusal"),
        };
        for (locale, key) in [("", "code"), ("en", "en"), ("de", "de")] {
            let Publication::Refused(message) = refusal(reason, target, locale) else { panic!("expected refusal"); };
            assert_eq!(message, row[key].as_str().unwrap());
        }
    }
}
