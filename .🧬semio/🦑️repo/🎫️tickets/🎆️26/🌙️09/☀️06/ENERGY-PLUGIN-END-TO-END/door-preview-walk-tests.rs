use super::*;
use std::cell::Cell;
struct Mock { id: SourceId, hosts: Vec<u32>, windows: Vec<u32>, doors: Vec<u32>, reads: Cell<usize>, fail: bool }
impl Source for Mock {
 fn identity(&self)->SourceId{self.id}
 fn hosts(&self)->usize{self.hosts.len()}
 fn openings(&self,f:Family)->usize{match f{Family::Window=>self.windows.len(),Family::Door=>self.doors.len()}}
 fn host_work(&self,_:usize)->Result<u64,Failure>{Ok(2)}
 fn opening_work(&self,_:Family,_:usize)->Result<u64,Failure>{Ok(3)}
 fn host_id(&self,n:usize)->Result<u32,Failure>{self.reads.set(self.reads.get()+1);if self.fail{Err(Failure::Source)}else{self.hosts.get(n).copied().ok_or(Failure::Source)}}
 fn opening_host(&self,f:Family,n:usize)->Result<u32,Failure>{self.reads.set(self.reads.get()+1);if self.fail{return Err(Failure::Source)}match f{Family::Window=>self.windows.get(n),Family::Door=>self.doors.get(n)}.copied().ok_or(Failure::Source)}
}
fn mock()->Mock{let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let numbers=|key:&str|fixture[key].as_array().unwrap().iter().map(|x|x.as_u64().unwrap()as u32).collect();Mock{id:SourceId{operation:1,generation:2,address:3},hosts:numbers("hosts"),windows:numbers("windows"),doors:numbers("doors"),reads:Cell::new(0),fail:false}}
fn full()->Grant{Grant{fuel:u64::MAX,copy_bytes:usize::MAX,items:1,cancelled:false}}
#[test]
fn denied_cancelled_and_failed_observations_do_not_change_owner(){let source=mock();let mut walker=HostWalk::default();let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();for case in fixture["admissionCases"].as_array().unwrap(){let grant=match case["deny"].as_str().unwrap(){"fuel"=>Grant{fuel:0,..full()},"copy"=>Grant{copy_bytes:0,..full()},"item"=>Grant{items:0,..full()},"cancel"=>Grant{cancelled:true,..full()},_=>panic!("unknown admission vector")};let before=walker;assert_eq!(walker.step(&source,grant).unwrap().work,0);assert_eq!(walker,before);assert_eq!(source.reads.get(),0);}let mut failure=mock();failure.fail=true;assert_eq!(walker.step(&failure,full()),Err(Failure::Source));assert_eq!(walker,HostWalk::default());walker.step(&source,full()).unwrap();let before=walker;let mut replacement=mock();replacement.id.generation+=1;assert_eq!(walker.step(&replacement,full()),Err(Failure::ChangedSource));assert_eq!(walker,before);}
#[test]
fn fixture_visits_only_hosted_windows_then_doors_in_stable_bays(){let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let source=mock();let mut walker=HostWalk::default();let mut events=Vec::new();for _ in 0..100{let turn=walker.step(&source,full()).unwrap();assert!(turn.work>0);if let Some(event)=turn.event{events.push(event);if event==Event::Done{break}}}let expected=fixture["expected"].as_array().unwrap();let mut i=0;for row in expected{let windows=row["windows"].as_array().unwrap();let doors=row["doors"].as_array().unwrap();let Event::Host{id,count,..}=events[i]else{panic!("host")};assert_eq!(id,row["host"].as_u64().unwrap()as u32);assert_eq!(count,windows.len()+doors.len());i+=1;for (bay,rank) in windows.iter().enumerate(){assert_eq!(events[i],Event::Opening{family:Family::Window,rank:rank.as_u64().unwrap()as usize,bay});i+=1;}for (offset,rank) in doors.iter().enumerate(){assert_eq!(events[i],Event::Opening{family:Family::Door,rank:rank.as_u64().unwrap()as usize,bay:windows.len()+offset});i+=1;}assert_eq!(events[i],Event::EndHost);i+=1;}assert_eq!(events[i],Event::Done);}
