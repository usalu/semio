//! 🧪️ Stroke paint commands preserve other layer fields and their inverse restores the original.
use semio_s_artifact_draw_drawing_editor_commands::edit_stroke_paint::{plan,EditStrokePaint};
use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot,layer_base,find_drawing_layer};
use semio_s_artifact_draw_drawing_mutations::{DrawingMutation,inverse_drawing_mutation};

#[test]
fn typed_stroke_paint_cases_preserve_geometry_and_undo() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
 let baseline:serde_json::Value=serde_json::from_str(include_str!("../../../../../🧬️schema/✅️validation/🧪️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let mut raw=baseline["base"].clone();
  if row["locked"]==true{raw["layers"][0]["children"][0]["locked"]=true;}
  if row["parentLocked"]==true{raw["layers"][0]["locked"]=true;}
  if row["removeStroke"]==true{raw["layers"][0]["children"][0]["attributes"]["stroke"]=serde_json::Value::Null;}
  let document:DrawingSnapshot=serde_json::from_value(raw).unwrap();
  let command=EditStrokePaint{layer_id:row["layerId"].as_str().unwrap().into(),edit:Box::new(serde_json::from_value(row["edit"].clone()).unwrap())};
  let result=plan(&command,&document);
  if let Some(error)=row["error"].as_str(){assert_eq!(result.unwrap_err(),error,"{}",row["name"]);continue;}
  let mutation=result.unwrap();let DrawingMutation::ReplaceLayerStroke(ref changed)=mutation else{panic!("stroke mutation expected")};
  let original=layer_base(find_drawing_layer(&document,&command.layer_id).unwrap());
  let mut expected=original.attributes.stroke.clone().unwrap();
  expected.paint=Some(serde_json::from_value(row["paint"].clone()).unwrap());
  assert_eq!(changed.stroke.as_ref(),Some(&expected),"{}",row["name"]);
  let inverse=inverse_drawing_mutation(&document,&mutation).unwrap();let mut after=document.clone();
  semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&mutation).unwrap();
  let changed_layer=layer_base(find_drawing_layer(&after,&command.layer_id).unwrap());
  assert_eq!(changed_layer.attributes.fill,original.attributes.fill);
  let mut restored=after.clone();for operation in inverse{semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut restored,&operation).unwrap();}
  assert_eq!(restored,document);
 }
}

#[test]
fn fill_also_rejects_a_missing_pattern_asset() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
 let baseline:serde_json::Value=serde_json::from_str(include_str!("../../../../../🧬️schema/✅️validation/🧪️.json")).unwrap();
 let document:DrawingSnapshot=serde_json::from_value(baseline["base"].clone()).unwrap();let row=&fixture["fillMissingPattern"];
 let command=semio_s_artifact_draw_drawing_editor_commands::edit_fill::EditFill{layer_id:row["layerId"].as_str().unwrap().into(),edit:Box::new(serde_json::from_value(row["edit"].clone()).unwrap())};
 assert_eq!(semio_s_artifact_draw_drawing_editor_commands::edit_fill::plan(&command,&document).unwrap_err(),row["error"].as_str().unwrap());
}
