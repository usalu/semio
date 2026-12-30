//! 🖼️ Incremental replacement compatibility against texture image references.
use super::{index_of,GltfDocument,GltfJson};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ImageCompatibilityStep{Pending,Compatible,Incompatible}
#[derive(Default)]
pub struct ImageCompatibility{texture:usize,outer:usize,inner:usize,stage:u8,result:Option<ImageCompatibilityStep>}
impl ImageCompatibility{
 fn next_texture(&mut self){self.texture+=1;self.outer=0;self.inner=0;self.stage=0}
 /// 🔎️ Examines at most one texture or object member and preserves first-member lookup semantics.
 pub fn step(&mut self,document:&GltfDocument,image:usize,webp:bool)->ImageCompatibilityStep{
  if let Some(result)=self.result{return result}let Some(texture)=document.textures.get(self.texture) else{self.result=Some(ImageCompatibilityStep::Compatible);return ImageCompatibilityStep::Compatible};
  if webp{if texture.source==Some(image){self.result=Some(ImageCompatibilityStep::Incompatible);return ImageCompatibilityStep::Incompatible}self.next_texture();return ImageCompatibilityStep::Pending}
  let Some(GltfJson::Object(extensions))=texture.extensions.as_ref() else{self.next_texture();return ImageCompatibilityStep::Pending};
  if self.stage==0{let Some((name,value))=extensions.get(self.outer) else{self.next_texture();return ImageCompatibilityStep::Pending};if name=="EXT_texture_webp"{if matches!(value,GltfJson::Object(_)){self.stage=1}else{self.next_texture()}}else{self.outer+=1}return ImageCompatibilityStep::Pending}
  let GltfJson::Object(members)=&extensions[self.outer].1 else{unreachable!()};let Some((name,value))=members.get(self.inner) else{self.next_texture();return ImageCompatibilityStep::Pending};if name=="source"{if index_of(Some(value))==Some(image){self.result=Some(ImageCompatibilityStep::Incompatible);return ImageCompatibilityStep::Incompatible}self.next_texture()}else{self.inner+=1}ImageCompatibilityStep::Pending
 }
}
