//! 📶️ Process viewer and editor expose localized, cancellable retained operations.
use semio_plugin::{ArtifactEditor, ArtifactViewer, ArtifactView, ConfigView, HistoryView, ViewModel};
use semio_plugin::app::ArtifactOperationProgress;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use semio_s_artifact_process_process3d_editor::Process3dPlayApp;
use semio_s_artifact_process_process3d_viewer::Process3dViewer;
use serde_json::Value;

fn find<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
 if node["key"] == key { return Some(node); }
 node["children"].as_array()?.iter().find_map(|child| find(child,key))
}
fn has_text(value: &Value, text: &str) -> bool {
 match value { Value::String(value) => value == text, Value::Array(values) => values.iter().any(|value| has_text(value,text)), Value::Object(values) => values.values().any(|value| has_text(value,text)), _ => false }
}
fn scene(role: &str, body: &str, locale: Locale, operations: &[ArtifactOperationProgress]) -> Value {
 let snapshot = semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document();
 let history = HistoryView::empty();
 let doc = ArtifactView::new(&snapshot,&history).with_operations(operations);
 let view = ViewModel::new(locale,Terminology::Native);
 let tree = if role == "viewer" { let config=semio_plugin::NoConfig::default(); Process3dViewer::render(body,&doc,&ConfigView { snapshot:&config,window:None },&view).unwrap() }
 else { let config=semio_s_artifact_process_process3d_config::Process3dConfig::default(); Process3dPlayApp::render(body,&doc,&ConfigView { snapshot:&config,window:None },&view).unwrap() };
 serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap()).unwrap()
}
#[test]
fn process_workpiece_progress_exposes_exact_localized_cancellation() {
 let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
 let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for surface in fixture["surfaces"].as_array().unwrap() {
  let role=surface["role"].as_str().unwrap();let body=surface["body"].as_str().unwrap();let controller=surface["controller"].as_str().unwrap();
  let definition=if role=="viewer" { semio_s_artifact_process_process3d_viewer::create_process3d_viewer() } else { semio_s_artifact_process_process3d_editor::create_process3d_app() };
  assert_eq!(definition.controller_id,controller);
  let scope=if role=="viewer" { Process3dViewer::operation_progress_scope() } else { Process3dPlayApp::operation_progress_scope() };
  let semio_framework::kernel::UiDirtyScope::Partial { window_bodies,panel_bodies,utilities,tools,engagements,measures,labels }=scope else { panic!("workpiece progress scope") };
  assert_eq!(window_bodies,vec![body.to_string()]);assert!(panel_bodies.is_empty()&&!utilities&&!tools&&!engagements&&!measures&&!labels);
  for case in fixture["cases"].as_array().unwrap() {
   let locale=if case["locale"]=="en" {Locale::En}else{Locale::De};
   let operations=[ArtifactOperationProgress { tool_id:"copy".into(),actor:"test".into(),app_instance_id:1,window_id:None,operation_id:0x12,generation:0x34,label:LocalizedLabel::native("Copy","Kopieren"),completed_units:7, total_units: None,cancelling:case["cancelling"].as_bool().unwrap() }];
   let original=scene(role,body,locale,&[]);let tree=scene(role,body,locale,&operations);let key="framework.operation.0000000000000012";
   assert!(find(&original,"framework.operations").is_none());assert_eq!(tree["key"],format!("{body}.with-progress"));
   assert_eq!(tree["children"][1]["component"],original["component"],"workpiece surface preserved");
   assert!(has_text(&find(&tree,key).unwrap()["accessibility"],case["label"].as_str().unwrap()));
   let status=find(&tree,&format!("{key}.status")).unwrap();assert_eq!(status["accessibility"]["live"],"polite");assert!(has_text(&status["component"],case["caption"].as_str().unwrap()));
   assert_eq!(find(&tree,&format!("{key}.progress")).unwrap()["component"]["type"],"progress");
   let cancel=find(&tree,&format!("{key}.cancel")).unwrap();assert!(has_text(&cancel["component"],case["cancel"].as_str().unwrap()));assert_eq!(cancel["disabled"],case["cancelling"]);
   let binding=&cancel["bindings"][0];assert_eq!(binding["trigger"],"activate");assert_eq!(binding["action"]["scope"],controller);assert_eq!(binding["action"]["name"],"cancelTypedOperation");assert_eq!(binding["action"]["version"],1);assert_eq!(binding["args"]["operationId"],fixture["operationId"]);assert_eq!(binding["args"]["generation"],fixture["generation"]);
   assert!(find(&scene(role,"unrelated",locale,&operations),"framework.operations").is_none());
  }
 }
}
