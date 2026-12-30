//! 🧪️ Runs the topology cursor using the live codec's own schema and typed errors.
#![allow(dead_code)]
extern crate self as semio_s_artifact_stdio_psd;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs"] mod schema;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/⚠️errors/🦀️.rs"] mod errors;
pub use errors::PsdError;
pub use schema::PsdLayer;
#[path = "psd-topology-draft.rs"] mod draft;
use draft::{PsdSectionSource, PsdTopology, TopologyEvent};

struct Records(Vec<(PsdLayer,u32)>);
impl PsdSectionSource for Records {
 fn len(&self)->usize { self.0.len() }
 fn record(&self,index:usize)->Option<(&PsdLayer,u32)> { self.0.get(index).map(|(layer,section)|(layer,*section)) }
}
fn label(error:&PsdError)->&'static str { match error { PsdError::Malformed(_) => "malformed", PsdError::Limit{..} => "limit", PsdError::Cancelled => "cancelled", _ => "unexpected" } }
fn main() {
 let args:Vec<_>=std::env::args().skip(1).collect();let budget:usize=args[0].parse().unwrap();let max_depth:usize=args[1].parse().unwrap();let cancel_after:isize=args[2].parse().unwrap();let max_layers:usize=args[3].parse().unwrap();
 let records=Records(args[4..].iter().map(|value|{let parts:Vec<_>=value.split('|').collect();let mut layer=PsdLayer{name:parts[1].into(),..Default::default()};if parts[2]=="1"{layer.group=Some(schema::PsdGroup::default())}(layer,parts[0].parse().unwrap())}).collect());
 let mut cursor=match PsdTopology::new(&records,max_layers,max_depth){Ok(cursor)=>cursor,Err(error)=>{println!("{}\t",label(&error));return}};let first=cursor.step(0);assert_eq!(first.work,0);assert!(first.event.is_none());assert!(first.result.is_ok());
 let mut events=Vec::new();let mut iterations=0;
 loop {
  if events.len() as isize==cancel_after {cursor.cancel()}
  let turn=cursor.step(budget.max(1));assert!(turn.work<=1);iterations+=1;assert!(iterations<=records.len()+2);
  if let Err(error)=turn.result {assert!(!cursor.complete());let later=cursor.step(7);assert_eq!(later.work,0);assert!(later.result.is_err());println!("{}\t{}",label(&error),events.join(","));break}
  if let Some(event)=turn.event {events.push(match event {TopologyEvent::BeginGroup{depth}=>format!("begin:{depth}"),TopologyEvent::Layer{depth,layer}=>format!("layer:{depth}:{}",layer.name),TopologyEvent::EndGroup{depth,layer,open}=>format!("end-{}:{depth}:{}",if open{"open"}else{"closed"},layer.name)});}
  if turn.done {assert!(cursor.complete());cursor.cancel();assert!(!cursor.complete());assert!(matches!(cursor.step(1).result,Err(PsdError::Cancelled)));println!("ok\t{}",events.join(","));break}
 }
}
