//! 🧪️ One logo twice on a page and again in a second file, and a picture of equal size with other pixels.
use std::collections::BTreeSet;
use serde_json::Value;
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
use super::PictureNaming;

fn picture(row:&Value)->(String,DrawingImageAsset){
 (row["key"].as_str().unwrap().to_owned(),serde_json::from_value(row.clone()).unwrap())
}

#[test]
fn every_distinct_picture_is_added_once_across_files(){
 let law:Value=serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap();
 let (mut held,mut added)=(BTreeSet::new(),Vec::new());
 for file in law["files"].as_array().unwrap(){
  let mut naming=PictureNaming::new(law["seed"].as_str().unwrap().to_owned(),file.as_array().unwrap().iter().map(picture).collect());
  let mut turns=0;
  while !naming.turn(&mut held){turns+=1;assert!(turns<64);}
  for row in file.as_array().unwrap(){let key=row["key"].as_str().unwrap();assert_eq!(naming.renamed.get(key).map(String::as_str),law["expect"]["keys"][key].as_str(),"{key}");}
  added.extend(naming.into_assets().into_iter().map(|(name,_)|name));
 }
 assert_eq!(serde_json::json!(added),law["expect"]["assets"]);
}
