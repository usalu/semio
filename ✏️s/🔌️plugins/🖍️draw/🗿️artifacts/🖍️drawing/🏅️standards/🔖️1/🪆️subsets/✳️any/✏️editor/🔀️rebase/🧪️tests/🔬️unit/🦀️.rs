//! 🧪️ The shared cases of the import settling and of the renaming helper.
use super::*;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;

fn law()->serde_json::Value{serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap()}
fn path(id:&str)->DrawingLayerNode{
 let identity=DrawingIdentity::admit(id.to_string().into()).unwrap();
 semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity,id,Default::default())
}
fn group(id:&str,length:u64,locked:bool)->DrawingLayerNode{
 let mut base=layer_base(&path(id)).clone();
 base.locked=locked;
 DrawingLayerNode::Group(semio_s_artifact_draw_drawing_model::DrawingGroupBody{base,isolation:false,children:(0..length).map(|at|path(&format!("{id}-child{at}"))).collect::<Vec<_>>().into()})
}
/// 🖼️ One row of `width` transparent pixels, so that another width is another content.
fn asset(width:u64)->DrawingImageAsset{semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(width as u32,1,vec![[0u8;4];width as usize]).unwrap()}
fn drawing(current:&serde_json::Value)->DrawingSnapshot{
 let mut document=DrawingSnapshot::default();
 document.layers=current["groups"].as_array().unwrap().iter().map(|row|group(row[0].as_str().unwrap(),row[1].as_u64().unwrap(),row[2]=="locked")).collect::<Vec<_>>().into();
 for (id,bytes) in current["assets"].as_object().unwrap(){document.assets.cold_insert(id.clone().into(),asset(bytes.as_u64().unwrap()));}
 document
}

#[test]
fn an_import_settles_the_same_original_at_every_round(){
 let law=law();
 let emission=&law["emission"];
 let mutations=vec![
  DrawingMutation::ImportImageAsset(ImportImageAsset{asset_id:emission["asset"]["id"].as_str().unwrap().to_string().into(),asset:asset(emission["asset"]["width"].as_u64().unwrap())}),
  DrawingMutation::CreateLayer(CreateLayer{parent_id:emission["create"]["parent"].as_str().map(|parent|parent.to_string().into()),index:emission["create"]["index"].as_u64().map(|index|index as usize),layer:Box::new(group("n",1,false))}),
 ];
 for case in law["cases"].as_array().unwrap(){
  let rounds=case["rounds"].as_array().cloned().unwrap_or_else(||vec![case.clone()]);
  for round in rounds{
   let result=rebase_import(&drawing(&round["current"]),&mutations);
   let mut steps=vec![serde_json::json!("skip");mutations.len()];
   let mut built=Vec::new();
   for step in result.mutations{
    match step{
     PublicationStep::Keep(at)=>steps[at]=serde_json::json!("keep"),
     PublicationStep::New(DrawingMutation::CreateLayer(create))=>built.push(serde_json::json!(["new",parent_of(&create),create.index])),
     PublicationStep::New(_)=>panic!("only creations are rebuilt"),
    }
   }
   if let Some(new)=built.pop(){steps[1]=new;}
   assert_eq!(serde_json::json!(steps),round["steps"],"{}",case["id"]);
  }
 }
}

#[test]
fn a_taken_id_gets_the_next_free_one(){
 for case in law()["rename"].as_array().unwrap(){
  let mut document=DrawingSnapshot::default();
  document.layers=case["taken"].as_array().unwrap().iter().map(|id|path(id.as_str().unwrap())).collect::<Vec<_>>().into();
  let mutations=case["created"].as_array().unwrap().iter().map(|id|DrawingMutation::CreateLayer(CreateLayer{parent_id:None,index:None,layer:Box::new(path(id.as_str().unwrap()))})).collect::<Vec<_>>();
  assert_eq!(serde_json::json!(rename_taken_ids(&document,&mutations)),case["renamed"],"{}",case["id"]);
 }
}
