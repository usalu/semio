//! 🧪️ A refused view becomes a localized notice that names the view and the refusal.
use super::*;

#[test]
fn a_refused_view_is_replaced_by_a_localized_notice_that_names_it() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🩹️refused-view/🔣️.json")).unwrap();
    let refusal = PluginAssemblyError::new(fixture["code"].as_str().unwrap(), "fixed UI admission failed at ui-node-list.admission");
    for case in fixture["cases"].as_array().unwrap() {
        let locale = if case["locale"] == "de" { semio_ui_locale::Locale::De } else { semio_ui_locale::Locale::En };
        let tree = refused_view_tree(fixture["body"].as_str().unwrap(), locale, &refusal).unwrap();
        let Component::Text(props) = &tree.root.component else { panic!("a refused view is a text notice") };
        assert_eq!(props.value.0.as_str(), case["notice"].as_str().unwrap());
    }
}
