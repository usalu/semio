#![allow(dead_code)]
extern crate self as semio_s_artifact_stdio_ifc_4_model;
extern crate self as semio_s_artifact_stdio_ifc_4_mutations;
extern crate self as semio_framework_value;
#[macro_export] macro_rules! artifact_retire_leaf {($($kind:ty),+ $(,)?)=>{}}
pub mod standards { pub mod v4 { pub mod subsets { pub mod any { pub mod schema {
 pub mod snapshot {
  #[derive(Clone,Debug,PartialEq)] pub struct IfcTypedValue {pub name:String,pub items:Vec<IfcValue>}
  #[derive(Clone,Debug,PartialEq)] pub enum IfcValue {Unset,Derived,Integer(i64),Real(f64),String(String),Binary(String),Enum(String),Reference(u64),Aggregate(Vec<IfcValue>),TypedValue(IfcTypedValue)}
  #[derive(Clone,Debug,PartialEq)] pub struct IfcComplexType {pub name:String,pub args:Vec<IfcValue>}
  #[derive(Clone,Debug,PartialEq)] pub struct IfcEntity {pub id:u64,pub name:String,pub args:Vec<IfcValue>,pub complex:Vec<IfcComplexType>}
  #[derive(Clone,Debug,PartialEq)] pub struct IfcHeader {pub file_description:Vec<IfcValue>,pub file_name:Vec<IfcValue>,pub file_schema:Vec<IfcValue>}
  #[derive(Clone,Debug,PartialEq)] pub struct IfcSnapshot {pub schema:String,pub header:IfcHeader,pub entities:Vec<IfcEntity>}
 }
 pub mod mutations {
  use super::snapshot::IfcValue;
  pub mod set_entity_arg {use super::IfcValue;#[derive(Clone,Debug,PartialEq)] pub struct SetEntityArg {pub id:u64,pub index:usize,pub value:IfcValue}}
  #[derive(Clone,Debug,PartialEq)] pub enum IfcMutation {SetEntityArg(set_entity_arg::SetEntityArg)}
 }
}}}}}
#[path="ifc-native-beam-resize.rs"] mod candidate;
fn main() {}
