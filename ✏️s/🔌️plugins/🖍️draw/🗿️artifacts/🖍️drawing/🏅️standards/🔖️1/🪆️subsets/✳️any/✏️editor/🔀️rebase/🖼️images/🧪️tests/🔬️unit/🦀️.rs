//! 🧪️ The shared cases of settling images: each emission is settled with the drawing the ones before it left.
use super::*;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::{default_drawing_transform,layer_base,DrawingGroupBody,DrawingImageAsset,DrawingImageBody,DrawingLayerBase};
use semio_s_artifact_draw_drawing_structure::create_layer::mutation::CreateLayer;
use semio_s_artifact_draw_drawing_structure::import_image_asset::mutation::ImportImageAsset;
use semio_s_artifact_draw_drawing_style::update_image::mutation::UpdateImage;

fn law()->serde_json::Value{serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap()}
fn rows(value:&serde_json::Value)->&[serde_json::Value]{value.as_array().map_or(&[],Vec::as_slice)}
fn text(value:&serde_json::Value)->String{value.as_str().unwrap().to_string()}
fn picture(name:&str)->DrawingImageAsset{semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(1,1,vec![[name.as_bytes()[0],0,0,255]]).unwrap()}
fn base(id:&str)->DrawingLayerBase{DrawingLayerBase{id:id.to_string().into(),name:id.to_string().into(),visible:true,locked:false,opacity:1.0,blend_mode:"normal".to_string().into(),transform:default_drawing_transform(),attributes:Default::default()}}
fn image(id:&str,key:&str)->DrawingLayerNode{DrawingLayerNode::Image(DrawingImageBody{base:base(id),image_key:key.to_string().into(),width:1.0,height:1.0,crop:None})}
fn path(id:&str)->DrawingLayerNode{semio_s_artifact_draw_drawing_model::create_drawing_path_layer(DrawingIdentity::admit(id.to_string().into()).unwrap(),id,Default::default())}
fn drawing(state:&serde_json::Value)->DrawingSnapshot{
 let mut document=DrawingSnapshot::default();
 let groups=rows(&state["groups"]).iter().map(|row|{
  let id=text(&row[0]);
  let mut own=base(&id);
  own.locked=row[2]=="locked";
  DrawingLayerNode::Group(DrawingGroupBody{base:own,isolation:false,children:(0..row[1].as_u64().unwrap()).map(|at|path(&format!("{id}-child{at}"))).collect::<Vec<_>>().into()})
 });
 let images=rows(&state["images"]).iter().map(|row|image(&text(&row[0]),&text(&row[1])));
 document.layers=groups.chain(images).collect::<Vec<_>>().into();
 for name in rows(&state["assets"]){document.assets.cold_insert(text(name).into(),picture(&text(name)));}
 document
}
fn emission(row:&serde_json::Value)->Vec<DrawingMutation>{
 let mut mutations=Vec::new();
 if let Some(name)=row["asset"].as_str(){mutations.push(DrawingMutation::ImportImageAsset(ImportImageAsset{asset_id:name.to_string().into(),asset:picture(name)}));}
 let key=row["asset"].as_str().or(row["uses"].as_str()).unwrap();
 mutations.push(match row["replace"].as_str(){
  Some(layer)=>DrawingMutation::UpdateImage(UpdateImage{layer_id:layer.to_string().into(),image_key:key.to_string().into(),width:1.0,height:1.0,crop:None}),
  None=>DrawingMutation::CreateLayer(CreateLayer{parent_id:row["parent"].as_str().map(|parent|parent.to_string().into()),index:row["index"].as_u64().map(|index|index as usize),layer:Box::new(image(row["layer"].as_str().unwrap(),key))}),
 });
 mutations
}
fn apply(document:&mut DrawingSnapshot,mutation:&DrawingMutation){
 match mutation{
  DrawingMutation::ImportImageAsset(import)=>{
   assert!(document.assets.get(&import.asset_id).is_none(),"an asset is added once");
   document.assets.cold_insert(import.asset_id.clone(),import.asset.clone());
  }
  DrawingMutation::CreateLayer(create)=>{
   let mut layers=document.layers.iter().cloned().collect::<Vec<_>>();
   match &create.parent_id{
    None=>layers.insert(create.index.unwrap_or(layers.len()),(*create.layer).clone()),
    Some(parent)=>{
     let Some(DrawingLayerNode::Group(group))=layers.iter_mut().find(|node|layer_base(node).id==*parent) else{panic!("parent")};
     let mut children=group.children.iter().cloned().collect::<Vec<_>>();
     children.insert(create.index.unwrap_or(children.len()),(*create.layer).clone());
     group.children=children.into();
    }
   }
   document.layers=layers.into();
  }
  DrawingMutation::UpdateImage(_)=>{}
  _=>panic!("unexpected mutation"),
 }
}
fn ids<'a>(nodes:impl Iterator<Item=&'a DrawingLayerNode>)->Vec<String>{nodes.map(|node|layer_base(node).id.to_string_owner()).collect()}

#[test]
fn images_settle_with_the_drawing_as_it_is(){
 for case in rows(&law()["cases"]){
  let start=drawing(&case["start"]);
  let mut current=drawing(if case["current"].is_null(){&case["start"]}else{&case["current"]});
  let expect=&case["expect"];
  let mut selection=serde_json::Value::Null;
  let mut refused=false;
  for row in rows(&case["publish"]){
   let mutations=emission(row);
   match settle(&start,&current,&mutations){
    PublicationRebase::Settled(result)=>{
     for step in result.mutations{match step{PublicationStep::Keep(at)=>apply(&mut current,&mutations[at]),PublicationStep::New(mutation)=>apply(&mut current,&mutation)}}
     if let Some(writes)=result.selection{selection=serde_json::json!(writes.into_iter().flat_map(|write|write.targets).map(|target|target.id).collect::<Vec<_>>());}
    }
    PublicationRebase::Refused(_)=>refused=true,
    PublicationRebase::Unhandled=>panic!("{}",case["id"]),
   }
  }
  assert_eq!(refused,expect=="refused","{}",case["id"]);
  if refused{continue;}
  let mut assets=(0..current.assets.len()).filter_map(|at|current.assets.entry_at(at)).map(|(key,_)|key.to_string_owner()).collect::<Vec<_>>();
  assets.sort();
  assert_eq!(serde_json::json!(assets),expect["assets"],"{}",case["id"]);
  assert_eq!(serde_json::json!(ids(current.layers.iter())),expect["root"],"{}",case["id"]);
  for (name,children) in expect["groups"].as_object().into_iter().flatten(){
   let Some(DrawingLayerNode::Group(group))=current.layers.iter().find(|node|layer_base(node).id.eq_str(name)) else{panic!("group")};
   assert_eq!(&serde_json::json!(ids(group.children.iter())),children,"{}",case["id"]);
  }
  assert_eq!(selection,expect["selection"],"{}",case["id"]);
 }
}
