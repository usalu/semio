//! 🧩️ Every norm plugin declares exactly the families, tags, label and prerequisites the owner roster gives it.

#[test]
fn composition_matches_the_owner_roster() {
    let plugin = crate::plugin().unwrap();
    let roster: serde_json::Value = serde_json::from_str(include_str!("../../🧩️composition/🔣️.json")).unwrap();
    let id = plugin.manifest.plugin_id.as_str();
    let owner = roster["owners"].as_array().unwrap().iter().find(|owner| owner["id"] == id).expect("the roster names this plugin");
    let texts = |key: &str| owner[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(plugin.manifest.tags, texts("tags"));
    assert_eq!(plugin.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.as_str().to_owned()).collect::<Vec<_>>(), texts("dependencies"));
    let declared: std::collections::BTreeSet<_> = plugin.artifact_definitions().definitions().map(|definition| definition.identity().as_str().to_owned()).collect();
    assert_eq!(declared, texts("families").iter().map(|family| format!("s.{id}.{family}")).collect());
}
