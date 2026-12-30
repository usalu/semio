//! 🧪️ The geometry window offers exactly the downloads its body supports and names the missing condition otherwise.

use super::*;
use semio_s_artifact_norm_iso16757_model::part_2::GeometryNode;

const OBJECT: &str = "geom-valve-50";
const PRODUCT: &str = "product-cv";

#[test]
fn the_window_offers_each_supported_download_and_explains_the_others() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).expect("cases");
    for case in &cases {
        let mut document = Iso16757Snapshot::reference_fixture();
        let object = document.geometry.objects.get_mut(OBJECT).expect("object");
        let parameters = case["parameters"].as_object().expect("parameters").iter().map(|(name, value)| (name.clone(), value.as_f64().expect("number"))).collect();
        object.shape = Some(GeometryNode::Primitive { kind: case["kind"].as_str().expect("kind").into(), parameters });
        object.parameter_bindings.cold_clear();
        if case["bound"].as_bool() == Some(true) {
            object.parameter_bindings.cold_insert("width".into(), "parameter".into());
        }
        let offers: Vec<&str> = case["offers"].as_array().expect("offers").iter().map(|action| action.as_str().expect("action")).collect();
        for locale in [Locale::En, Locale::De] {
            let below = semio_s_plugin_norm_app_surface::render_text("window").expect("window");
            let node = render(below, &document, &[PRODUCT.to_owned()], &TreeWindows::unhosted(), locale).expect("downloads");
            let shown = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("projection");
            for format in &FORMATS {
                let offered = offers.contains(&format.action);
                assert!(shown.contains(&chrome(format.title.0, format.title.1, locale)), "{} {} title: {shown}", case["id"], format.action);
                assert_eq!((format.supports)(document.geometry.objects.get(OBJECT).expect("object")), offered, "{} {}", case["id"], format.action);
                assert_eq!(shown.contains(&chrome(format.condition.0, format.condition.1, locale)), !offered, "{} {} condition: {shown}", case["id"], format.action);
            }
            assert_eq!(shown.contains("geometryId"), !offers.is_empty(), "{} raises a download only where one is offered", case["id"]);
        }
    }
}
