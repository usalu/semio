//! 📐️ Shared preview text family and layout values.
use semio_framework_value::{DslValue,FromValue,ToValue,ValueError,ValueRefusalKind};

#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::FromValue,semio_framework_value::ToValue,semio_framework_value::RetainedClone,semio_framework_value::RetireOwned,semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum DrawingTextFamily {
    Anta,
    #[value(rename = "Kelly Slab")] KellySlab,
    #[value(rename = "Share Tech Mono")] ShareTechMono,
    #[value(rename = "Noto Emoji")] NotoEmoji,
}
impl DrawingTextFamily {
    pub const ALL:[Self;4]=[Self::Anta,Self::KellySlab,Self::ShareTechMono,Self::NotoEmoji];
    pub fn parse(value:&str)->Option<Self>{match value{"Anta"=>Some(Self::Anta),"Kelly Slab"=>Some(Self::KellySlab),"Share Tech Mono"=>Some(Self::ShareTechMono),"Noto Emoji"=>Some(Self::NotoEmoji),_=>None}}
    pub const fn as_str(self)->&'static str{match self{Self::Anta=>"Anta",Self::KellySlab=>"Kelly Slab",Self::ShareTechMono=>"Share Tech Mono",Self::NotoEmoji=>"Noto Emoji"}}
}

#[derive(Clone,Copy,Debug,PartialEq,semio_framework_value::RetainedClone,semio_framework_value::RetireOwned)]
pub struct DrawingTextAffine { pub a:f64,pub b:f64,pub c:f64,pub d:f64,pub e:f64,pub f:f64 }
impl DrawingTextAffine {
    pub const fn as_array(self)->[f64;6]{[self.a,self.b,self.c,self.d,self.e,self.f]}
    fn from_array([a,b,c,d,e,f]:[f64;6])->Result<Self,ValueError>{if [a,b,c,d,e,f].iter().any(|v|!v.is_finite()){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"text transform must be finite"))}Ok(Self{a,b,c,d,e,f})}
}
impl FromValue for DrawingTextAffine {
    fn from_value(value:DslValue)->Result<Self,ValueError>{Self::from_array(<[f64;6]>::from_value(value)?)}
    fn from_value_controlled(value:&DslValue,control:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<Self,ValueError>{Self::from_array(<[f64;6]>::from_value_controlled(value,control)?)}
}
impl ToValue for DrawingTextAffine {
    fn to_value(&self)->DslValue{self.as_array().to_value()}
    fn to_value_controlled(&self,control:&mut semio_framework_value::native_encoding::NativeEncodeControl<'_>)->Result<DslValue,ValueError>{self.as_array().to_value_controlled(control)}
}
impl semio_framework_pack_json::ArtifactCanonicalJsonTree for DrawingTextAffine {
    fn canonical_tree_node(&self)->Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>,ValueError>{Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Array(6))}
    fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree,ValueError>{match ordinal{0=>Ok(&self.a),1=>Ok(&self.b),2=>Ok(&self.c),3=>Ok(&self.d),4=>Ok(&self.e),5=>Ok(&self.f),_=>Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"text affine ordinal exceeded"))}}
    fn canonical_tree_key(&self,_:usize)->Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>,ValueError>{Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"text affine has no keys"))}
}

#[derive(Clone,Debug,PartialEq,semio_framework_value::FromValue,semio_framework_value::ToValue,semio_framework_value::RetainedClone,semio_framework_value::RetireOwned,semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(deny_unknown_fields,validate = "validate_layout",validate_controlled = "validate_layout_controlled")]
pub struct DrawingTextLayout {pub content:String,pub family:DrawingTextFamily,pub x:f64,pub y:f64,pub size:f64,pub transform:DrawingTextAffine}
fn validate_layout(value:&DrawingTextLayout)->Result<(),ValueError>{if !value.x.is_finite()||!value.y.is_finite()||!value.size.is_finite()||value.size<=0.0||value.transform.as_array().iter().any(|v|!v.is_finite()){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"invalid drawing text layout"))}Ok(())}
fn validate_layout_controlled(value:&DrawingTextLayout,control:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<(),ValueError>{control.step()?;validate_layout(value)}
