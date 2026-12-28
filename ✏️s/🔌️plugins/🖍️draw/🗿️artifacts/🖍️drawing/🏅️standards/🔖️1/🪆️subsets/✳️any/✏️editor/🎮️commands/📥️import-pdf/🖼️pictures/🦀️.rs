//! 🖼️ One asset per distinct picture of one PDF import, named by their stored content hash.
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use semio_s_artifact_draw_drawing_model::{DrawingImageAsset,DrawingLayerNode};
use semio_s_artifact_draw_drawing_model::picture_pixels::asset_name;

/// 🔀️ The one switch for sharing between imports: until an unused asset can be removed safely, the import's seed keeps its names its own.
pub fn asset_key(content:&str,seed:&str)->String{format!("{content}-{seed}")}

/// 🪪️ The naming of the pictures of some layers; `held` carries the names the import has already emitted.
pub struct PictureNaming{seed:String,pending:VecDeque<(String,DrawingImageAsset)>,renamed:BTreeMap<String,String>,assets:Vec<(String,DrawingImageAsset)>}

impl PictureNaming{
 pub fn new(seed:String,assets:Vec<(String,DrawingImageAsset)>)->Self{Self{seed,pending:assets.into(),renamed:BTreeMap::new(),assets:Vec::new()}}
 /// 👣️ Names one picture by its stored hash; true once every picture is named.
 pub fn turn(&mut self,held:&mut BTreeSet<String>)->bool{
  let Some((key,asset))=self.pending.pop_front() else{return true;};
  let content=asset_key(&asset_name(&asset),&self.seed);
  self.renamed.insert(key,content.clone());
  if held.insert(content.clone()){self.assets.push((content,asset));}
  self.pending.is_empty()
 }
 /// 🔁️ Points every image layer of `node` at its picture's name.
 pub fn rename(&self,node:&mut DrawingLayerNode){
  match node{
   DrawingLayerNode::Image(image)=>if let Some(name)=self.renamed.get(&image.image_key.to_string_owner()){image.image_key=name.clone().into();},
   DrawingLayerNode::Group(group)=>{
    let mut children=std::mem::take(&mut group.children).into_iter().collect::<Vec<_>>();
    for child in &mut children{self.rename(child);}
    group.children=children.into_iter().collect();
   }
   _=>{}
  }
 }
 /// 📤️ The pictures to add, each once, in the order first seen.
 pub fn into_assets(self)->Vec<(String,DrawingImageAsset)>{self.assets}
}

#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
