use super::*;
use super::super::{Grant, SourceId, Source, HostWalk, Family, Event};
use std::cell::Cell;
struct Mock { id: SourceId, edges: Vec<Option<TopologyEdge>>, reads: Cell<usize>, fail: bool, windows: Vec<u32>, doors: Vec<u32> }
impl TopologySource for Mock {
 fn identity(&self) -> SourceId { self.id }
 fn rows(&self) -> usize { self.edges.len() }
 fn row_work(&self, _: usize) -> Result<u64, TopologyFailure> { Ok(3) }
 fn row(&self, rank: usize) -> Result<Option<TopologyEdge>, TopologyFailure> { self.reads.set(self.reads.get()+1); if self.fail { Err(TopologyFailure::Source) } else { self.edges.get(rank).copied().ok_or(TopologyFailure::Source) } }
}
impl Source for Mock {
 fn identity(&self)->SourceId{self.id}
 fn hosts(&self)->usize{self.edges.len()}
 fn openings(&self,f:Family)->usize{match f{Family::Window=>self.windows.len(),Family::Door=>self.doors.len()}}
 fn host_work(&self,_:usize)->Result<u64,super::super::Failure>{Ok(3)}
 fn opening_work(&self,_:Family,_:usize)->Result<u64,super::super::Failure>{Ok(3)}
 fn host_id(&self,n:usize)->Result<u32,super::super::Failure>{self.edges.get(n).map(|row|row.map(|e|e.id).unwrap_or(44)).ok_or(super::super::Failure::Source)}
 fn opening_host(&self,f:Family,n:usize)->Result<u32,super::super::Failure>{match f{Family::Window=>self.windows.get(n),Family::Door=>self.doors.get(n)}.copied().ok_or(super::super::Failure::Source)}
}
fn edge(id:u32, from:[f64;3], to:[f64;3]) -> Option<TopologyEdge> { Some(TopologyEdge{id,from,to}) }
fn source() -> Mock { Mock { id:SourceId{operation:1,generation:2,address:3}, edges:vec![edge(42,[8.0,6.0,0.0],[0.0,6.0,0.0]),edge(40,[0.0,0.0,0.0],[8.0,0.0,0.0]),edge(43,[0.0,6.0,0.0],[0.0,0.0,0.0]),edge(41,[8.0,0.0,0.0],[8.0,6.0,0.0]),None], reads:Cell::new(0), fail:false, windows:vec![40,40], doors:vec![41] } }
fn grant() -> Grant { Grant{fuel:u64::MAX,copy_bytes:usize::MAX,items:1,cancelled:false} }
fn run(source:&Mock) -> Result<bool, TopologyFailure> { let mut cursor=TopologyCursor::default();for _ in 0..1000 {if cursor.step(source,grant())?.complete{return Ok(true)}}Err(TopologyFailure::Source)}
#[test]
fn shuffled_650_admits_and_invalid_topologies_refuse() {
 assert_eq!(run(&source()),Ok(true));
 let mut gap=source();gap.edges[3]=None;assert_eq!(run(&gap),Err(TopologyFailure::Invalid));
 let mut duplicate=source();duplicate.edges.push(duplicate.edges[1]);assert_eq!(run(&duplicate),Err(TopologyFailure::Invalid));
 let mut branch=source();branch.edges.push(edge(900,[8.0,0.0,0.0],[8.0,-3.0,0.0]));assert_eq!(run(&branch),Err(TopologyFailure::Invalid));
 let mut bow=source();bow.edges=vec![edge(1,[0.0,0.0,0.0],[2.0,2.0,0.0]),edge(2,[2.0,2.0,0.0],[0.0,2.0,0.0]),edge(3,[0.0,2.0,0.0],[2.0,0.0,0.0]),edge(4,[2.0,0.0,0.0],[0.0,0.0,0.0])];assert_eq!(run(&bow),Err(TopologyFailure::Invalid));
 let mut two=source();two.edges.extend([edge(70,[20.0,0.0,0.0],[21.0,0.0,0.0]),edge(71,[21.0,0.0,0.0],[21.0,1.0,0.0]),edge(72,[21.0,1.0,0.0],[20.0,1.0,0.0]),edge(73,[20.0,1.0,0.0],[20.0,0.0,0.0])]);assert_eq!(run(&two),Err(TopologyFailure::Invalid));
}
#[test]
fn denial_cancellation_failure_and_replacement_leave_cursor_unchanged() {
 let data=source();let mut cursor=TopologyCursor::default();for denied in [Grant{fuel:0,..grant()},Grant{copy_bytes:0,..grant()},Grant{items:0,..grant()},Grant{cancelled:true,..grant()}] {let old=cursor;assert_eq!(cursor.step(&data,denied).unwrap().work,0);assert_eq!(cursor,old);assert_eq!(data.reads.get(),0);}
 let mut failing=source();failing.fail=true;assert_eq!(cursor.step(&failing,grant()),Err(TopologyFailure::Source));assert_eq!(cursor,TopologyCursor::default());
 assert!(cursor.step(&data,grant()).unwrap().work>0);let old=cursor;let mut replacement=source();replacement.id.generation+=1;assert_eq!(cursor.step(&replacement,grant()),Err(TopologyFailure::ChangedSource));assert_eq!(cursor,old);assert_eq!(replacement.reads.get(),0);
}

#[test]
fn paid_topology_turn_denial_and_success_keep_source_bound() {
 let data=source();let mut cursor=TopologyCursor::default();let mut sequence=0;let mut receipt=Default::default();
 let mut denied=semio_plugin::StepContext::new(semio_framework_job::OperationId(1),semio_framework_job::Generation(2),semio_framework_job::StepBudget::new(1,u64::MAX,semio_framework_value::RetainedCloneGrant::default()),semio_framework_job::root_cancel_token(),||Some(0),&mut sequence,&mut receipt);
 assert_eq!(cursor.step_paid(&data,&mut denied).unwrap(),None);assert_eq!(cursor,TopologyCursor::default());assert_eq!(data.reads.get(),0);drop(denied);
 let mut complete=false;for _ in 0..1000 {let mut receipt=Default::default();let copy=std::mem::size_of::<TopologyCursor>()+std::mem::size_of::<bool>();let grant=semio_framework_value::RetainedCloneGrant::one_payload_turn(copy,1);let mut cx=semio_plugin::StepContext::new(semio_framework_job::OperationId(1),semio_framework_job::Generation(2),semio_framework_job::StepBudget::new(1,u64::MAX,grant),semio_framework_job::root_cancel_token(),||Some(0),&mut sequence,&mut receipt);if cursor.step_paid(&data,&mut cx).unwrap()==Some(true){complete=true;break}}assert!(complete);
}

#[test]
fn paid_snapshot_topology_accepts_shuffled_bestest_650() {
 let mut model=semio_s_plugin_energy_engine_bestest::model("650").expect("case 650");model.surfaces.swap(0,2);
 let snapshot=semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot::from_model(&model).expect("snapshot");
 let mut cursor=TopologyCursor::default();let mut sequence=0;let mut complete=false;
 for _ in 0..1000 { let mut receipt=Default::default();let copy=std::mem::size_of::<TopologyCursor>()+std::mem::size_of::<bool>();let grant=semio_framework_value::RetainedCloneGrant::one_payload_turn(copy,1);let mut cx=semio_plugin::StepContext::new(semio_framework_job::OperationId(1),semio_framework_job::Generation(2),semio_framework_job::StepBudget::new(1,u64::MAX,grant),semio_framework_job::root_cancel_token(),||Some(0),&mut sequence,&mut receipt);if cursor.step_snapshot(&snapshot,&mut cx).unwrap()==Some(true){complete=true;break} }
 assert!(complete);
}

#[test]
fn paid_validated_host_placements_feed_typed_opening_walk() {
 let data=source();let mut proof=TopologyCursor::default();let mut ready=false;for _ in 0..1000 {if proof.step(&data,grant()).unwrap().complete{ready=true;break}}assert!(ready);
 let mut sequence=0;let mut receipt=Default::default();let mut cx=semio_plugin::StepContext::new(semio_framework_job::OperationId(1),semio_framework_job::Generation(2),semio_framework_job::StepBudget::new(1,u64::MAX,semio_framework_value::RetainedCloneGrant::one_payload_turn(std::mem::size_of::<TopologyPlacement>(),1)),semio_framework_job::root_cancel_token(),||Some(0),&mut sequence,&mut receipt);
 let mut placement=proof.begin_placement_paid(&data,&mut cx).unwrap().expect("funded placement");drop(cx);let mut placed=Vec::new();
 for _ in 0..1000 {let mut receipt=Default::default();let copy=std::mem::size_of::<TopologyPlacement>()+std::mem::size_of::<Option<TopologyPlacementEvent>>();let mut cx=semio_plugin::StepContext::new(semio_framework_job::OperationId(1),semio_framework_job::Generation(2),semio_framework_job::StepBudget::new(1,u64::MAX,semio_framework_value::RetainedCloneGrant::one_payload_turn(copy,1)),semio_framework_job::root_cancel_token(),||Some(0),&mut sequence,&mut receipt);if let Some(row)=placement.step_paid(&data,&mut cx).unwrap(){placed.push((row.id,row.offset));if row.last{break}}}
 assert_eq!(placed,vec![(40,0.0),(41,8.0),(42,14.0),(43,22.0)]);
 let mut walk=HostWalk::default();let mut host=0;let mut openings=Vec::new();for _ in 0..1000{if let Some(event)=walk.step(&data,grant()).unwrap().event{match event{Event::Host{id,..}=>host=id,Event::Opening{family,rank,bay}=>openings.push((host,family,rank,bay)),Event::Done=>break,_=>{}}}}
 assert_eq!(openings,vec![(40,Family::Window,0,0),(40,Family::Window,1,1),(41,Family::Door,0,0)]);
}

#[test]
fn paid_refusal_is_charged_without_committing_the_cursor() {
 let mut data=source();data.fail=true;let mut cursor=TopologyCursor::default();let mut sequence=0;let mut receipt=Default::default();let copy=std::mem::size_of::<TopologyCursor>()+std::mem::size_of::<bool>();let mut cx=semio_plugin::StepContext::new(semio_framework_job::OperationId(1),semio_framework_job::Generation(2),semio_framework_job::StepBudget::new(1,u64::MAX,semio_framework_value::RetainedCloneGrant::one_payload_turn(copy,1)),semio_framework_job::root_cancel_token(),||Some(0),&mut sequence,&mut receipt);
 assert!(cursor.step_paid(&data,&mut cx).is_err());assert_eq!(cursor,TopologyCursor::default());assert_eq!(data.reads.get(),1);assert_eq!(cx.retained_progress().copied_items,1);
}
