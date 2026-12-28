//! 🧪️ Every key a command source refuses with has its own notice in both languages.

use super::*;

#[test]
fn every_refusal_of_the_command_sources_has_a_translated_notice() {
    let sources = [
        include_str!("../../../../../✏️editor/🎮️commands/🦀️.rs"),
        include_str!("../../../../../✏️editor/🎮️commands/🎚️properties/🦀️.rs"),
        include_str!("../../../../../✏️editor/🎮️commands/📥️import/🦀️.rs"),
        include_str!("../../../../../✏️editor/🎮️commands/🧰️records/🦀️.rs"),
        include_str!("../../../👓️view/🦀️.rs"),
        include_str!("../../../../../✏️editor/🧭️edit-rules/🦀️.rs"),
    ];
    for key in sources.iter().flat_map(|source| source.split("refuse(\"").skip(1)).filter_map(|rest| rest.split('"').next()) {
        assert!(REFUSALS.iter().any(|row| row.1 == key), "{key}");
    }
    assert!(REFUSALS.iter().all(|row| row.2 != row.3 && !row.3.is_empty()));
    assert_eq!(notices().len(), REFUSALS.iter().map(|row| row.0).collect::<std::collections::BTreeSet<_>>().len());
}

#[test]
fn every_notice_passes_the_rules_the_plugin_assembly_applies() {
    assert_eq!(semio_framework::validate_fault_notices(&semio_framework::fault_notice_definitions(notices())), []);
}


#[test]
fn duplicate_package_path_has_an_actionable_notice_in_both_languages() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::import_package;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("duplicate-package-notice.json")).unwrap();
    let files = fixture["files"].as_array().unwrap().iter().map(|file| {
        (file[0].as_str().unwrap().to_string(), file[1].as_str().unwrap().as_bytes().to_vec())
    }).collect();
    let finding = import_package(files).err().unwrap();
    assert_eq!(Some(finding.code), fixture["key"].as_str());
    assert_eq!(Some(finding.pointer.as_str()), fixture["reported"].as_str());
    let fault = refuse(finding.code);
    assert_eq!(Some(fault.code.as_str()), fixture["code"].as_str());
    let notice = REFUSALS.iter().find(|row| row.0 == fault.code.as_str()).unwrap();
    assert_eq!(Some(notice.2), fixture["en"].as_str());
    assert_eq!(Some(notice.3), fixture["de"].as_str());
}
