#[allow(unused_imports)]
use crate::{FlowContentChild, FlowSnapshot};
#[allow(unused_imports)]
use framework_schema::ArtifactSchema;
use crate::standards::v1::subsets::any::schema::*;

#[semio_framework_async_macros::async_test]
async fn widget_id_and_kind_label_agree_across_variants() {
    let widget = Widget::InputSlider { id: "slider".into(), label: "Number".into(), value: 3.0, min: 0.0, max: 10.0, step: 0.1 };
    assert_eq!(widget_id(&widget), "slider");
    assert_eq!(widget_kind_label(&widget), "inputSlider");
    assert_eq!(widget_tree_label(&widget), "slider (slider)");
}

#[test]
fn plugin_graph_manifest_lists_exactly_the_widget_kinds() {
    use semio_framework_dsl_record::DslVariants;
    let manifest: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../../../../../../🕸️manifest.json")).expect("plugin graph manifest");
    let declared: Vec<&str> = manifest["nodeKinds"].as_array().expect("nodeKinds").iter().map(|kind| kind["id"].as_str().expect("node kind id")).collect();
    let kinds: Vec<String> = semio_framework_artifact_flow_flow::Widget::variants().into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(declared, kinds);
}
