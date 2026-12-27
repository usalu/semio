//! 🗂️ The `stdio-bim` composition registers exactly the IFC and BCF surfaces its committed descriptor declares: every dialect has one editor and one viewer, the hosted kinds belong to `stdio`, and the activation kinds are the owners' own artifact kinds.
//! [committed descriptor](../../🧩️component/🔣️.json)

use std::collections::BTreeMap;

/// 🛂️ The committed descriptor of the component.
fn committed() -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧩️component/🔣️.json")).expect("committed descriptor file")).expect("committed descriptor JSON")
}

/// 🔌️ The assembled plugin.
fn assembled() -> semio_plugin::Plugin<semio_hub_stdio_bim::StdioBimApps> {
    semio_hub_stdio_bim::plugin().unwrap_or_else(|error| panic!("stdio-bim assembly: {error}"))
}

/// 🔤️ One descriptor string field.
fn text(row: &serde_json::Value, key: &str) -> String {
    row[key].as_str().unwrap_or_else(|| panic!("descriptor field {key}")).to_string()
}

#[test]
fn manifest_tags_name_its_families() {
    assert_eq!(assembled().manifest.tags, ["stdio", "3d-artifacts"]);
}

#[test]
fn the_assembly_registers_the_apps_of_the_committed_descriptor() {
    let plugin = assembled();
    let committed = committed();
    let expected: Vec<(String, String, String, String)> = committed["manifest"]["apps"].as_array().expect("descriptor apps").iter().map(|app| (text(app, "id"), text(&app["dialect"], "artifactKind"), text(&app["dialect"], "standard"), text(&app["dialect"], "subset"))).collect();
    let actual: Vec<(String, String, String, String)> = plugin.manifest.apps.iter().map(|app| (app.id.clone(), app.dialect.artifact_kind.clone(), app.dialect.standard.clone(), app.dialect.subset.clone())).collect();
    assert!(!expected.is_empty(), "the committed descriptor declares apps");
    assert_eq!(actual, expected);
}

#[test]
fn every_registered_dialect_has_exactly_one_editor_and_one_viewer() {
    let plugin = assembled();
    let mut roles: BTreeMap<(String, String, String), Vec<String>> = BTreeMap::new();
    for app in &plugin.manifest.apps {
        roles.entry((app.dialect.artifact_kind.clone(), app.dialect.standard.clone(), app.dialect.subset.clone())).or_default().push(app.id.clone());
    }
    assert_eq!(roles.len() * 2, plugin.manifest.apps.len());
    for ((kind, standard, subset), mut ids) in roles {
        ids.sort();
        assert_eq!(ids, vec![format!("{kind}@{standard}/{subset}#editor"), format!("{kind}@{standard}/{subset}#viewer")]);
    }
}

#[test]
fn the_assembly_registers_the_ifc_and_bcf_standards_of_the_building_artifacts() {
    let plugin = assembled();
    let mut standards: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for app in &plugin.manifest.apps {
        let row = standards.entry(app.dialect.artifact_kind.clone()).or_default();
        if !row.contains(&app.dialect.standard) {
            row.push(app.dialect.standard.clone());
        }
    }
    let ifc = semio_s_artifact_stdio_ifc::definition().unwrap_or_else(|_| panic!("ifc definition")).identity().as_str().to_string();
    let bcf: String = semio_s_artifact_stdio_bcf::artifact_kind().id;
    assert_eq!(standards.keys().cloned().collect::<Vec<_>>(), { let mut kinds = vec![ifc.clone(), bcf.clone()]; kinds.sort(); kinds });
    assert_eq!(standards[&ifc], ["2x3", "4", "4x3"]);
    assert_eq!(standards[&bcf], ["2.1"]);
}

#[test]
fn the_hosted_kinds_and_activations_match_the_committed_descriptor() {
    let plugin = assembled();
    let committed = committed();
    let hosted: Vec<(String, String, String)> = plugin.manifest.hosted_artifact_kinds.iter().map(|row| (row.id.clone(), row.schema.clone(), row.owner.clone())).collect();
    let expected: Vec<(String, String, String)> = committed["manifest"]["hostedArtifactKinds"].as_array().expect("descriptor hosted kinds").iter().map(|row| (text(row, "id"), text(row, "schema"), text(row, "owner"))).collect();
    assert!(!hosted.is_empty() && hosted.iter().all(|(_, _, owner)| owner == "stdio"), "every hosted kind belongs to stdio");
    assert_eq!(hosted.iter().collect::<std::collections::BTreeSet<_>>().len(), hosted.len(), "assembled hosted kinds must be unique");
    assert_eq!(expected.iter().collect::<std::collections::BTreeSet<_>>().len(), expected.len(), "committed hosted kinds must be unique");
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("hosted-kind fixture");
    let required: Vec<(String, String, String)> = fixture["hostedArtifactKinds"].as_array().expect("fixture hosted kinds").iter().map(|row| (text(row, "id"), text(row, "schema"), text(row, "owner"))).collect();
    assert_eq!(required.len(), 4, "fixture declares four hosted kinds");
    assert_eq!(required.iter().collect::<std::collections::BTreeSet<_>>().len(), required.len(), "fixture hosted kinds must be unique");
    assert_eq!(hosted.iter().collect::<std::collections::BTreeSet<_>>(), required.iter().collect::<std::collections::BTreeSet<_>>(), "assembled hosted kinds must match the independent contract");
    assert_eq!(hosted, expected);
    let activations: Vec<String> = committed["activationEvents"].as_array().expect("descriptor activations").iter().map(|event| text(&event["onArtifactKind"], "kind")).collect();
    let ifc = semio_s_artifact_stdio_ifc::definition().unwrap_or_else(|_| panic!("ifc definition")).identity().as_str().to_string();
    let bcf: String = semio_s_artifact_stdio_bcf::artifact_kind().id;
    assert_eq!(activations, vec![ifc, bcf]);
}
