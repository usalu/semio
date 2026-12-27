//! 🔤️ Authored text selects one exact shipped family without inferred substitution.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetainedClone,semio_framework_value::RetireOwned,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"),derive(serde::Serialize,serde::Deserialize))]
#[value(rename_all="camelCase")]
#[cfg_attr(any(test, feature = "testkit"),serde(rename_all="camelCase"))]
pub enum DrawingFontFamily{Anta,KellySlab,ShareTechMono,NotoEmoji,LibertinusSerif}
impl DrawingFontFamily{
 pub const fn as_str(self)->&'static str{match self{Self::Anta=>"anta",Self::KellySlab=>"kellySlab",Self::ShareTechMono=>"shareTechMono",Self::NotoEmoji=>"notoEmoji",Self::LibertinusSerif=>"libertinusSerif"}}
 pub const fn catalog_family(self)->&'static str{match self{Self::Anta=>"Anta",Self::KellySlab=>"Kelly Slab",Self::ShareTechMono=>"Share Tech Mono",Self::NotoEmoji=>"Noto Emoji",Self::LibertinusSerif=>"Libertinus Serif"}}
 /// 𝑰 Whether the family ships an italic face.
 pub const fn has_italic(self)->bool{matches!(self,Self::LibertinusSerif)}
 /// ⚖️ Whether the family ships a face of this weight and slant; no other face is ever derived from one.
 pub const fn has_face(self,weight:u16,italic:bool)->bool{weight==400&&(!italic||self.has_italic())}
 /// 🔤️ Catalogue name of the face that sets the family upright or italic.
 pub const fn face(self,italic:bool)->&'static str{match(self,italic){(Self::LibertinusSerif,true)=>"Libertinus Serif Italic",_=>self.catalog_family()}}
 pub fn from_catalog_family(value:&str)->Result<Self,&'static str>{match value{"Anta"=>Ok(Self::Anta),"Kelly Slab"=>Ok(Self::KellySlab),"Share Tech Mono"=>Ok(Self::ShareTechMono),"Noto Emoji"=>Ok(Self::NotoEmoji),"Libertinus Serif"|"Libertinus Serif Italic"=>Ok(Self::LibertinusSerif),_=>Err("drawing.text.font")}}
 pub fn parse(value:&str)->Result<Self,&'static str>{match value{"anta"=>Ok(Self::Anta),"kellySlab"=>Ok(Self::KellySlab),"shareTechMono"=>Ok(Self::ShareTechMono),"notoEmoji"=>Ok(Self::NotoEmoji),"libertinusSerif"=>Ok(Self::LibertinusSerif),_=>Err("drawing.text.font")}}
}
