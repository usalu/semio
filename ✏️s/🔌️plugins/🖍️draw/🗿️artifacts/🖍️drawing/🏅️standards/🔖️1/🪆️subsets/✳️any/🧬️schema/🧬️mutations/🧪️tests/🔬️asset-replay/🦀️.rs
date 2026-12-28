//! 🧪️ Picture assets under undo: every log order and withdrawn set, and the domain inverses, against the shared cases.
use super::*;
use crate::text::apply_drawing_mutation;
use semio_framework_diagnostic::Severity;
use semio_s_artifact_draw_drawing_model::{default_drawing_transform,layer_base,DrawingImageAsset,DrawingImageBody,DrawingLayerBase,DrawingLayerNode};
use semio_s_artifact_draw_drawing_structure::create_layer::mutation::CreateLayer;
use semio_s_artifact_draw_drawing_structure::delete_layer::mutation::DeleteLayer;
use semio_s_artifact_draw_drawing_structure::import_image_asset::mutation::ImportImageAsset;
use semio_s_artifact_draw_drawing_structure::remove_image_asset::mutation::RemoveImageAsset;
use semio_s_artifact_draw_drawing_style::update_image::mutation::UpdateImage;

fn law()->serde_json::Value{serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()}
fn rows(value:&serde_json::Value)->&[serde_json::Value]{value.as_array().map_or(&[],Vec::as_slice)}
fn text(value:&serde_json::Value)->String{value.as_str().unwrap().to_string()}
fn picture(name:&str)->DrawingImageAsset{semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(1,1,vec![[name.as_bytes()[0],0,0,255]]).unwrap()}
fn image(id:&str,key:&str)->DrawingLayerNode{
 let base=DrawingLayerBase{id:id.to_string().into(),name:id.to_string().into(),visible:true,locked:false,opacity:1.0,blend_mode:"normal".to_string().into(),transform:default_drawing_transform(),attributes:Default::default()};
 DrawingLayerNode::Image(DrawingImageBody{base,image_key:key.to_string().into(),width:1.0,height:1.0,crop:None})
}
fn import(name:&str)->DrawingMutation{DrawingMutation::ImportImageAsset(ImportImageAsset{asset_id:name.to_string().into(),asset:picture(name)})}
fn create(layer:&str,key:&str)->DrawingMutation{DrawingMutation::CreateLayer(CreateLayer{parent_id:None,index:None,layer:Box::new(image(layer,key))})}
fn mutation(row:&serde_json::Value)->DrawingMutation{
 match row["mutation"].as_str().unwrap(){
  "importImageAsset"=>import(&text(&row["asset"])),
  "createLayer"=>create(&text(&row["layer"]),&text(&row["picture"])),
  "updateImage"=>DrawingMutation::UpdateImage(UpdateImage{layer_id:text(&row["layer"]).into(),image_key:text(&row["picture"]).into(),width:1.0,height:1.0,crop:None}),
  other=>panic!("{other}"),
 }
}
fn refused(document:&DrawingSnapshot,mutation:&DrawingMutation)->bool{protocol::ColdMutation::diff(mutation,document).into_parts().1.iter().any(|message|message.level>=Severity::Error)}
fn state(document:&DrawingSnapshot)->(serde_json::Value,serde_json::Value){
 let mut assets=(0..document.assets.len()).filter_map(|at|document.assets.entry_at(at)).map(|(key,_)|key.to_string_owner()).collect::<Vec<_>>();
 assets.sort();
 let layers=document.layers.iter().map(|node|{let DrawingLayerNode::Image(image)=node else{panic!("image layer")};[layer_base(node).id.to_string_owner(),image.image_key.to_string_owner()]}).collect::<Vec<_>>();
 (serde_json::json!(assets),serde_json::json!(layers))
}

#[test]
fn withdrawing_an_edit_keeps_every_picture_another_edit_shows(){
 let law=law();
 for case in rows(&law["replay"]){
  let mut document=DrawingSnapshot::default();
  let mut lost=Vec::new();
  for name in rows(&case["log"]).iter().map(text){
   if rows(&case["reverted"]).iter().any(|row|text(row)==name){continue;}
   for (at,row) in rows(&law["edits"][&name]).iter().enumerate(){
    let mutation=mutation(row);
    if refused(&document,&mutation){lost.push(format!("{name}#{at}"));}
    apply_drawing_mutation(&mut document,&mutation).unwrap();
   }
  }
  let (assets,layers)=state(&document);
  assert_eq!((assets,layers,serde_json::json!(lost)),(case["expect"]["assets"].clone(),case["expect"]["layers"].clone(),case["expect"]["refused"].clone()),"{case}");
 }
}

#[test]
fn domain_inverses_remove_a_picture_only_when_nothing_shows_it(){
 let law=law();
 for case in rows(&law["inverse"]){
  let mut document=DrawingSnapshot::default();
  let mut undo=std::collections::BTreeMap::new();
  for name in rows(&case["log"]).iter().map(text){
   let mut inverses=Vec::new();
   for row in rows(&law["edits"][&name]){
    let mutation=mutation(row);
    inverses.splice(0..0,protocol::ColdMutation::inverse(&mutation,&document).unwrap());
    apply_drawing_mutation(&mut document,&mutation).unwrap();
   }
   undo.insert(name,inverses);
  }
  for name in rows(&case["invert"]).iter().map(text){
   for mutation in &undo[&name]{
    assert!(matches!(mutation,DrawingMutation::DeleteLayer(DeleteLayer{..})|DrawingMutation::RemoveImageAsset(RemoveImageAsset{..})));
    assert!(!refused(&document,mutation),"{case}");
    apply_drawing_mutation(&mut document,mutation).unwrap();
   }
  }
  assert_eq!(state(&document),(case["expect"]["assets"].clone(),case["expect"]["layers"].clone()),"{case}");
 }
}

#[test]
fn remove_image_asset_is_remove_if_unused_and_restores_what_it_removed(){
 for case in rows(&law()["remove"]){
  let mut document=DrawingSnapshot::default();
  for name in rows(&case["assets"]).iter().map(text){apply_drawing_mutation(&mut document,&import(&name)).unwrap();}
  for row in rows(&case["layers"]){apply_drawing_mutation(&mut document,&create(&text(&row[0]),&text(&row[1]))).unwrap();}
  let before=document.clone();
  let remove=DrawingMutation::RemoveImageAsset(RemoveImageAsset{asset_id:text(&case["remove"]).into()});
  let inverse=protocol::ColdMutation::inverse(&remove,&document).unwrap();
  assert!(!refused(&document,&remove),"{}",case["id"]);
  apply_drawing_mutation(&mut document,&remove).unwrap();
  assert_eq!(state(&document).0,case["expect"]["assets"],"{}",case["id"]);
  assert_eq!(inverse.len(),rows(&case["expect"]["inverse"]).len(),"{}",case["id"]);
  for mutation in &inverse{apply_drawing_mutation(&mut document,mutation).unwrap();}
  assert_eq!(state(&document),state(&before),"{}",case["id"]);
 }
}
