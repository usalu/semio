//! 🗂️ The `stdio-media` composition registers exactly the surfaces its committed descriptor declares: every dialect has one editor and one viewer, the hosted kinds belong to `stdio`, and the activation kinds are the kinds of the registered apps.
//! [committed descriptor](../../🧩️component/🔣️.json)

use std::collections::{BTreeMap, BTreeSet};

/// 🛂️ The committed descriptor of the component.
fn committed() -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧩️component/🔣️.json")).expect("committed descriptor file")).expect("committed descriptor JSON")
}

/// 🔌️ The assembled plugin.
fn assembled() -> semio_plugin::Plugin<semio_hub_stdio_media::StdioMediaApps> {
    semio_hub_stdio_media::plugin().unwrap_or_else(|error| panic!("stdio-media assembly: {error}"))
}

/// 🔤️ One descriptor string field.
fn text(row: &serde_json::Value, key: &str) -> String {
    row[key].as_str().unwrap_or_else(|| panic!("descriptor field {key}")).to_string()
}

#[test]
fn media_owns_only_audio_apps() {
    let plugin = assembled();
    let kinds = plugin.manifest.apps.iter().map(|app| app.dialect.artifact_kind.as_str()).collect::<BTreeSet<_>>();
    assert_eq!(kinds, BTreeSet::from(["s.stdio.mp3", "s.stdio.wav"]));
    assert_eq!(plugin.manifest.tags, ["stdio"]);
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
    assert!(!roles.is_empty(), "the assembly registers apps");
    assert_eq!(roles.len() * 2, plugin.manifest.apps.len());
    for ((kind, standard, subset), mut ids) in roles {
        ids.sort();
        assert_eq!(ids, vec![format!("{kind}@{standard}/{subset}#editor"), format!("{kind}@{standard}/{subset}#viewer")]);
    }
}

#[test]
fn the_hosted_kinds_and_activations_match_the_committed_descriptor() {
    let plugin = assembled();
    let committed = committed();
    let hosted: Vec<(String, String, String)> = plugin.manifest.hosted_artifact_kinds.iter().map(|row| (row.id.clone(), row.schema.clone(), row.owner.clone())).collect();
    let expected: Vec<(String, String, String)> = committed["manifest"]["hostedArtifactKinds"].as_array().expect("descriptor hosted kinds").iter().map(|row| (text(row, "id"), text(row, "schema"), text(row, "owner"))).collect();
    assert!(!hosted.is_empty() && hosted.iter().all(|(_, _, owner)| owner == "stdio"), "every hosted kind belongs to stdio");
    assert_eq!(hosted, expected);
    let activations: BTreeSet<String> = committed["activationEvents"].as_array().expect("descriptor activations").iter().map(|event| text(&event["onArtifactKind"], "kind")).collect();
    let app_kinds: BTreeSet<String> = plugin.manifest.apps.iter().map(|app| app.dialect.artifact_kind.clone()).collect();
    assert_eq!(activations, app_kinds);
}
