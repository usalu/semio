use std::{collections::BTreeMap,sync::Arc};
use semio_framework_pixels::{RasterImage,retirement::{RasterLease,RasterSourceLease}};
fn main(){
 let fixture:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
 let mut images=BTreeMap::new();let mut owners=BTreeMap::new();
 for (key,image) in fixture["images"].as_object().unwrap(){
  let pixels=image["pixels"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
  let owner=Arc::new(RasterImage{width:image["width"].as_u64().unwrap() as u32,height:image["height"].as_u64().unwrap() as u32,pixels});
  images.insert(key.clone(),RasterLease(Arc::clone(&owner)));owners.insert(key.clone(),owner);
 }
 let sources:Vec<(String,RasterSourceLease)>=images.into_iter().map(|(key,image)|(key,RasterSourceLease::Contiguous(image))).collect();
 for (key,source) in sources {let RasterSourceLease::Contiguous(lease)=source else{panic!("wrong variant")};let owner=&owners[&key];assert!(Arc::ptr_eq(&lease.0,owner));assert_eq!(lease.pixels,owner.pixels);}
 let empty:BTreeMap<String,RasterLease>=BTreeMap::new();let sources:Vec<(String,RasterSourceLease)>=empty.into_iter().map(|(key,image)|(key,RasterSourceLease::Contiguous(image))).collect();assert!(sources.is_empty());
 println!("shared surface raster fixture: contiguous owners and empty sources pass");
}
