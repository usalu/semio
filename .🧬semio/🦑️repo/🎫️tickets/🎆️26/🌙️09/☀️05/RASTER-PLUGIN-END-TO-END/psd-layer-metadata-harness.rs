//! 🧪️ Uses the real PSD schema and errors with a small Raster-field stand-in.
#![allow(dead_code)]
extern crate self as semio_s_artifact_stdio_psd;
extern crate self as semio_s_artifact_raster_raster_model;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs"] mod schema;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/⚠️errors/🦀️.rs"] mod errors;
pub use schema::{PsdBlend,PsdLayer,PsdMask,PsdRect};pub use errors::PsdError;
#[derive(Clone,Copy)] pub enum RasterBlendMode{Normal,Multiply,Screen,Overlay,Darken,Lighten,ColorDodge,ColorBurn,HardLight,SoftLight,Difference,Exclusion,Hue,Saturation,Color,Luminosity}
impl RasterBlendMode{fn name(self)->&'static str{match self{Self::Normal=>"normal",Self::Multiply=>"multiply",Self::Screen=>"screen",Self::Overlay=>"overlay",Self::Darken=>"darken",Self::Lighten=>"lighten",Self::ColorDodge=>"colorDodge",Self::ColorBurn=>"colorBurn",Self::HardLight=>"hardLight",Self::SoftLight=>"softLight",Self::Difference=>"difference",Self::Exclusion=>"exclusion",Self::Hue=>"hue",Self::Saturation=>"saturation",Self::Color=>"color",Self::Luminosity=>"luminosity"}}}
pub struct RasterTransform{pub x:f64,pub y:f64,pub a:f64,pub b:f64,pub c:f64,pub d:f64}
impl Default for RasterTransform{fn default()->Self{Self{x:0.,y:0.,a:1.,b:0.,c:0.,d:1.}}}
#[path="psd-layer-metadata-draft.rs"] mod draft;
use draft::{LayerKind,MetadataLoss,PsdLayerMetadata};
fn bytes(s:&str)->Vec<u8>{assert_eq!(s.len()%2,0);s.as_bytes().chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect()}
fn label(e:&PsdError)->&'static str{match e{PsdError::Malformed(_)=>"malformed",PsdError::Limit{..}=>"limit",PsdError::Cancelled=>"cancelled",_=>"unexpected"}}
fn main(){
 let a:Vec<_>=std::env::args().skip(1).collect();let n=|i:usize|a[i].parse::<i64>().unwrap();let budget=n(0) as usize;let kind=match a[1].as_str(){"pixel"=>LayerKind::Pixel,"group"=>LayerKind::Group,"adjustment"=>LayerKind::Adjustment,_=>panic!("kind")};
 let rect=PsdRect{top:n(2) as i32,left:n(3) as i32,bottom:n(4) as i32,right:n(5) as i32};let key:[u8;4]=bytes(&a[10]).try_into().unwrap();
 let mask=if a[12]=="-"{None}else{Some(PsdMask{rect:PsdRect{top:0,left:0,bottom:1,right:1},flags:n(12) as u8,default_color:n(13) as u8,parameters:bytes(&a[14])})};
 let planes=if a[15].is_empty(){Vec::new()}else{a[15].split(',').map(|s|schema::PsdPlane{id:s.parse().unwrap(),data:vec![]}).collect()};
 let blocks=if a[16].is_empty(){Vec::new()}else{a[16].split(';').map(|s|{let(k,v)=s.split_once(':').unwrap();schema::PsdBlock{signature:*b"8BIM",key:bytes(k).try_into().unwrap(),data:bytes(v)}}).collect()};
 let layer=PsdLayer{name:"source".into(),rect,opacity:n(8) as u8,flags:n(9) as u8,blend:PsdBlend::from_key(key),clipping:n(11)!=0,mask,planes,blocks,..Default::default()};
 let mut cursor=match PsdLayerMetadata::new(&layer,kind,a[6].parse().unwrap(),a[7].parse().unwrap(),n(18) as usize,n(19) as usize){Ok(value)=>value,Err(e)=>{println!("{}",label(&e));return}};
 let zero=cursor.step(0);assert_eq!(zero.work,0);assert!(!zero.done);assert!(cursor.result().is_none());if n(17)==0{cursor.cancel()}
 let mut turns=0;let mut spent=0usize;loop{let cap=if n(17)>=0{budget.max(1).min((n(17) as usize).saturating_sub(spent).max(1))}else{budget.max(1)};let step=cursor.step(cap);assert!(step.work<=cap);spent+=step.work;turns+=1;assert!(turns<=layer.blocks.len()+layer.planes.len()+2);
  if let Err(e)=step.result{assert!(cursor.result().is_none());let later=cursor.step(8);assert_eq!(later.work,0);assert!(later.result.is_err());println!("{}",label(&e));break}
  if step.done{let m=cursor.result().unwrap();assert_eq!(m.name.as_ptr(),layer.name.as_ptr());assert_eq!(m.mask.map(|v|v as *const _),layer.mask.as_ref().map(|v|v as *const _));let mut losses=Vec::new();for(name,loss)in[("alpha-lock-unrepresented",MetadataLoss::AlphaLockUnrepresented),("blend-ranges",MetadataLoss::BlendRanges),("blend-unsupported",MetadataLoss::UnsupportedBlend),("layer-flags",MetadataLoss::LayerFlags),("mask-not-projected",MetadataLoss::MaskNotProjected),("mask-plane-missing",MetadataLoss::MaskPlaneMissing),("mask-refinement",MetadataLoss::MaskRefinement),("opaque-block",MetadataLoss::OpaqueBlock),("partial-protection",MetadataLoss::PartialProtection),("pass-through",MetadataLoss::PassThrough)]{if m.has_loss(loss){losses.push(name)}}
   let alpha=m.alpha_locked.map_or("-",|v|if v{"1"}else{"0"});let mask=m.mask.map_or_else(||"-:-".to_owned(),|v|format!("{}:{}",u8::from(!v.disabled()),v.default_color));
   let out=format!("ok|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",u8::from(m.visible),alpha,u8::from(m.locked),u8::from(m.clipping),m.blend_mode.name(),m.transform.x,m.transform.y,mask,losses.join(","),m.opacity,m.source_rect.left,m.source_rect.top);cursor.cancel();assert!(cursor.result().is_none());println!("{out}");break}
  if n(17)>0 && spent>=n(17) as usize{cursor.cancel()}
 }
}
