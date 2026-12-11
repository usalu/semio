extern crate self as semio_s_plugin_norm_compliance;
use std::collections::BTreeMap;
pub const F_RSI_MINIMUM:f64=0.70;
#[derive(Clone,Copy,Debug,PartialEq)] pub enum CheckStatus{Pass,Fail,Warning,Info,NotApplicable,UnverifiedBasis}
#[derive(Clone,Copy)] pub enum UnitId{Celsius,SquareMetreKelvinPerWatt,Percent,Metre,KilogramPerSquareMetre,One,Day,Millimetre}
#[derive(Clone,Copy)] pub enum AnnexChoice{De}
pub struct ClauseId; impl ClauseId{pub fn new(_: &str,_:&str,_:&str)->Self{Self}}
#[derive(Clone)] pub struct LocalizedCopy; impl LocalizedCopy{pub fn new(_:&str,_:&str)->Self{Self}}
pub struct SubjectRef; impl SubjectRef{pub fn new(_:&str,_:String,_:LocalizedCopy)->Self{Self}}
#[derive(Clone,Copy)] pub enum QuantityKind{Dimensionless,Temperature,Time,Length} pub struct Quantity{value:f64} impl Quantity{pub fn new(_:QuantityKind,value:f64)->Self{Self{value}}}
pub struct CheckResult{pub status:CheckStatus} pub struct Builder{status:CheckStatus}
impl CheckResult{pub fn assess(_:String,_:&str,_:ClauseId,_:SubjectRef,_:LocalizedCopy)->Builder{Builder{status:CheckStatus::UnverifiedBasis}}}
impl Builder{pub fn annex(self,_:AnnexChoice)->Self{self} pub fn status(mut self,s:CheckStatus)->Self{self.status=s;self} pub fn minimum(mut self,c:Quantity,m:Quantity)->Self{self.status=if c.value>=m.value{CheckStatus::Pass}else{CheckStatus::Fail};self} pub fn informative(mut self,_:Quantity)->Self{self.status=CheckStatus::Info;self} pub fn explanation(self,_:LocalizedCopy)->Self{self} pub fn build(self)->CheckResult{CheckResult{status:self.status}}}
pub mod design_case {
 use super::*;
 #[derive(Clone,Copy)] pub struct InputChoice; impl InputChoice {pub const fn new(_:&str,_:&str,_:&str)->Self{Self}}
 #[derive(Clone,Copy)] pub struct InputSpec {pub key:&'static str,pub scope:&'static str}
 impl InputSpec {
  pub const fn text(key:&'static str,_:&str,_:&str)->Self{Self{key,scope:""}}
  pub const fn choice(key:&'static str,_:&str,_:&str,_:&[InputChoice])->Self{Self{key,scope:""}}
  pub const fn number(key:&'static str,_:&str,_:&str,_:UnitId)->Self{Self{key,scope:""}}
  pub const fn scope(mut self,scope:&'static str)->Self{self.scope=scope;self}
  pub const fn range(self,_:f64,_:f64)->Self{self}
 }
 #[derive(Clone,Copy)] pub struct CaseEntry{pub id:&'static str,pub part:&'static str,pub clause:&'static str,pub en:&'static str,pub de:&'static str,pub inputs:&'static [&'static str],pub geometry:Option<()>}
 #[derive(Default)] pub struct Values{pub numbers:BTreeMap<String,f64>,pub texts:BTreeMap<String,String>}
 pub type CaseValues = Values;
 impl Values {pub fn with_text(mut self,key:&str,value:&str)->Self{self.texts.insert(key.into(),value.into());self}}
 #[derive(Default)] pub struct DesignCase{pub id:String,pub label_en:String,pub label_de:String,pub entry_id:String,pub values:Values}
 pub trait CaseCatalogue{fn entries()->Vec<CaseEntry>;fn vocabulary()->&'static [InputSpec];fn new_document_case(e:&CaseEntry,id:&str)->DesignCase{DesignCase{id:id.into(),label_en:e.en.into(),label_de:e.de.into(),entry_id:e.id.into(),values:Values::default()}}fn evaluate(e:&CaseEntry,a:AnnexChoice,c:&DesignCase)->Vec<CheckResult>;}
}
