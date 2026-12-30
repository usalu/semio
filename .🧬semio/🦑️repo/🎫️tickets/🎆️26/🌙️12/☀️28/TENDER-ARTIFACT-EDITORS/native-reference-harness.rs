#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save/🧮️declaration.rs"] mod declaration;
use semio_framework::{AppDefinition, SAVE_ARTIFACT_FILE_ACTION_ID};
#[test]
fn native_reference_fixture_uses_actual_app_types() {
 let descriptor: serde_json::Value=serde_json::from_str(include_str!("/Users/ueli/Documents/semio/🌎️hub/🧩️compositions/📑️tender/🧩️component/🔣️.json")).unwrap();
 let cases: serde_json::Value=serde_json::from_str(include_str!("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save/reference-save.json")).unwrap();
 let base=descriptor["manifest"]["apps"].as_array().unwrap().iter().find(|app|app["role"]=="editor").unwrap();
 for row in cases.as_array().unwrap() {
  let mut app=base.clone();
  app["commands"].as_array_mut().unwrap().retain(|v|v["id"]!="exportMediaFile");
  for command in app["commands"].as_array_mut().unwrap() {
   let id=command["id"].as_str().unwrap_or("").to_owned();
   if id=="saveArtifactFile"||id=="openArtifactFile" { for arg in command["args"].as_array_mut().unwrap() { match arg["id"].as_str().unwrap_or("") { "formatKind"=>arg["default"]=if id=="openArtifactFile" {row["open"].clone()} else {"s.test.tender".into()}, "extension"=>arg["default"]=".tendering".into(), "mediaType"=>arg["default"]="application/json".into(), "binary"=>arg["default"]=false.into(), _=>{} } } }
  }
  app["io"]["importFormats"]=if row["allowed"]==true {serde_json::json!(["s.test.tender"])} else {serde_json::json!([])};
  app["io"]["exportFormats"]=serde_json::json!(["s.test.tender"]);
  let port=app["io"]["ports"].as_array_mut().unwrap().iter_mut().find(|v|v["id"]=="artifact:native").unwrap(); port["kindId"]="s.test.tender".into(); port["direction"]=row["port"].clone();
  let app:AppDefinition=serde_json::from_value(app).unwrap();
  let actual=declaration::NativeMediaDeclaration::for_app(&app,SAVE_ARTIFACT_FILE_ACTION_ID);
  assert_eq!(actual.as_ref().map(|v|v.filename()),row["filename"].as_str());
 }
}
