//! 🧪️ The funded list editor equals the slot oracle on `Vec` and `PagedList` rows, runs every turn on its exact quote, changes nothing on a denied turn, leaks nothing when cancelled at any turn and takes turns that follow the shifted bytes, not the untouched rows.
use super::*;
use crate::retained::harness::Harness;
use crate::retained::list_plan::tests::{each_small_delta,oracle,Edits};
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::retained_clone::{OriginalEffectReply,RetainedCloneGrant,RetainedCloneSource,RetainedCloneStep};
use crate::retained::RetainedFieldPreparation;

#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned,semio_framework_value::RetainedClone)]
struct Row{id:u64,label:String,pad:Vec<u64>}
#[derive(Clone,Default,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
struct Patch{label:Option<String>,pad:Option<Vec<u64>>}
crate::retained_empty_option_patch!(Patch{label,pad});
crate::retained_row_patch!(pub patch_fields for Patch => Row{label:String,pad:Vec<u64>});
type Paged=PagedList<Row,{usize::MAX}>;
const BODY:usize=4096;
fn row(id:u64)->Row{Row{id,label:format!("row {id}"),pad:vec![id;3]}}
fn id(name:&str)->u64{let n:u64=name[1..].parse().unwrap();if name.starts_with('i'){1000+n}else{n}}
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
trait Build:RetainedListStore<Row>+Sized{fn build(ids:&[u64])->Self;}
impl Build for Vec<Row>{fn build(ids:&[u64])->Self{ids.iter().map(|&i|row(i)).collect()}}
impl Build for Paged{fn build(ids:&[u64])->Self{let mut list=Paged::new();for &i in ids{list.push(row(i))}list}}
fn ids<S:RetainedListStore<Row>>(store:&S)->Vec<u64>{(0..store.len()).map(|at|store.row(at).unwrap().id).collect()}
fn held<S:RetainedListStore<Row>>(editor:&RetainedListEditor<Row,S>)->Vec<u64>{editor.held().map(|row|row.id).collect()}
#[derive(Default,Clone,Copy)]
struct Stats{turns:usize,copy:usize}

fn turn<S:RetainedListStore<Row>>(h:&mut Harness,store:&mut S,editor:&mut RetainedListEditor<Row,S>,plan:&RetainedListPlan<'_,Edits>,created:&mut Vec<u64>,stats:&mut Stats){
 if let Some(k)=editor.needs_inserted(){let id=1000+k as u64;editor.stage_inserted(row(id)).ok().unwrap();created.push(id)}
 let d=editor.demand(&*store,plan,BODY).unwrap();let q=editor.work_demand(&*store,plan,BODY).unwrap();let g=grant(d);
 assert!(q>0);
 let mut denials=vec![RetainedCloneGrant{maximum_items:0,..g}];
 if d.copy_bytes>0{denials.push(RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-1,..g})}
 if d.capacity_bytes>0{denials.push(RetainedCloneGrant{maximum_capacity_bytes:g.maximum_capacity_bytes-1,..g})}
 if d.release_bytes>0{denials.push(RetainedCloneGrant{maximum_release_bytes:g.maximum_release_bytes-1,..g})}
 if d.depth>0{denials.push(RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g})}
 assert!(!editor.requires_original_birth()&&!editor.requires_original_control(),"native rows never need the original controller");
 let before=(ids(&*store),held(editor));
 for denied in denials{
  let r=h.turn(denied,q,&mut |e,r,rec|editor.advance(store,plan,BODY,None,e,r,rec));
  assert_eq!(r.work,0);assert_eq!(r.heap,(0,0));assert_eq!(r.result.unwrap().progress(),Default::default());assert_eq!((ids(&*store),held(editor)),before);
  assert_eq!(editor.demand(&*store,plan,BODY).unwrap(),d);assert_eq!(editor.work_demand(&*store,plan,BODY).unwrap(),q);
 }
 let r=h.turn(g,q,&mut |e,r,rec|editor.advance(store,plan,BODY,None,e,r,rec));
 assert!(r.work<=u128::from(q));r.result.unwrap();
 stats.turns+=1;stats.copy+=d.copy_bytes;assert!(stats.turns<20_000,"list editor stalled");
}
struct Child{field:RetainedFieldPreparation<Row>,source:RetainedCloneSource<Row>,id:u64}
const WORK:u64=4096;
fn denials(g:RetainedCloneGrant,d:RetirementDemand)->Vec<RetainedCloneGrant>{
 let mut denials=vec![RetainedCloneGrant{maximum_items:0,..g}];
 if d.copy_bytes>0{denials.push(RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-1,..g})}
 if d.capacity_bytes>0{denials.push(RetainedCloneGrant{maximum_capacity_bytes:g.maximum_capacity_bytes-1,..g})}
 if d.release_bytes>0{denials.push(RetainedCloneGrant{maximum_release_bytes:g.maximum_release_bytes-1,..g})}
 if d.depth>0{denials.push(RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g})}
 denials
}
fn prepare(h:&mut Harness,c:&mut Child,stats:&mut Stats){
 let d=c.field.demand(c.source.borrow(),BODY,WORK).unwrap();let g=grant(d);
 for denied in denials(g,d){
  let r=h.turn(denied,WORK,&mut |e,r,rec|if rec{c.field.recover_advance_into(c.source.borrow(),BODY,WORK,e,r)}else{c.field.advance_into(c.source.borrow(),BODY,WORK,e,r)});
  assert_eq!(r.heap,(0,0));assert_eq!(r.result.unwrap().progress(),Default::default());assert_eq!(c.field.demand(c.source.borrow(),BODY,WORK).unwrap(),d);
 }
 let r=h.turn(g,WORK,&mut |e,r,rec|if rec{c.field.recover_advance_into(c.source.borrow(),BODY,WORK,e,r)}else{c.field.advance_into(c.source.borrow(),BODY,WORK,e,r)});
 assert!(r.result.unwrap().progress().fits(g));stats.turns+=1;stats.copy+=d.copy_bytes;
}
fn stage<S:RetainedListStore<Row>>(h:&mut Harness,c:&mut Child,editor:&mut RetainedListEditor<Row,S>,g:RetainedCloneGrant)->(RetainedCloneStep,u128,(usize,usize)){
 let units=editor.stage_work_demand();
 h.native(g,units,|e|{let mut slot=None;drop(editor.stage_from(&mut c.field,e,OriginalEffectReply::borrow(&mut slot).unwrap()).unwrap());slot.take().unwrap().unwrap()})
}
fn hand_over<S:RetainedListStore<Row>>(h:&mut Harness,c:&mut Child,editor:&mut RetainedListEditor<Row,S>,stats:&mut Stats){
 let d=editor.stage_demand(&c.field).unwrap();let g=grant(d);
 for denied in denials(g,d){let(step,work,heap)=stage(h,c,editor,denied);assert_eq!(step.progress(),Default::default());assert_eq!((work,heap),(0,(0,0)));assert!(editor.needs_inserted().is_some());}
 let(step,work,heap)=stage(h,c,editor,g);assert!(matches!(step,RetainedCloneStep::Complete(_)));assert!(step.progress().fits(g));assert_eq!((work,heap),(1,(0,0)));
 assert!(editor.needs_inserted().is_none());stats.turns+=1;stats.copy+=d.copy_bytes;
}
fn close_child(h:&mut Harness,c:Child){
 let Child{mut field,source,..}=c;
 let(started,work,heap)=h.native(grant(field.begin_close_demand()),1,|e|field.begin_close_paid(e));assert_eq!((work,heap),(1,(0,0)));started.result.unwrap();
 let mut guard=0;
 while !field.terminal_is_empty(){guard+=1;assert!(guard<1000);let d=field.close_demand(BODY).unwrap();let w=field.close_work_demand(BODY).unwrap();let g=grant(d);let r=h.turn(g,w,&mut |e,r,rec|if rec{field.recover_close_into(BODY,e,r)}else{field.close_into(BODY,e,r)});assert!(r.result.unwrap().progress().fits(g));}
 h.close_source(source);
}
fn check_open<S:RetainedListStore<Row>>(store:&S,editor:&RetainedListEditor<Row,S>,created:&[u64],removed:&[u64])->Vec<u64>{
 let mut present=ids(store);present.extend(editor.held().map(|row|row.id));present.sort_unstable();
 assert!(present.windows(2).all(|pair|pair[0]!=pair[1]),"a row is owned twice");
 assert!(present.iter().all(|at|created.contains(at)),"a row appeared from nowhere");
 let missing:Vec<u64>=created.iter().copied().filter(|at|present.binary_search(at).is_err()).collect();
 assert!(missing.iter().all(|at|removed.contains(at)),"a row leaked: {missing:?}");
 missing
}
fn run<S:Build>(base:&[u64],e:&Edits,cancel:Option<usize>)->(Vec<u64>,Stats){run_as::<S>(base,e,cancel,false)}
fn run_as<S:Build>(base:&[u64],e:&Edits,cancel:Option<usize>,cloned:bool)->(Vec<u64>,Stats){
 let mut h=Harness::new();let mut store=S::build(base);let plan=RetainedListPlan::new(e,base.len());
 let mut editor=RetainedListEditor::<Row,S>::new(&plan).unwrap();
 let removed:Vec<u64>=e.removed.iter().map(|&at|base[at]).collect();let mut created=base.to_vec();let mut stats=Stats::default();
 let mut child:Option<Child>=None;
 while !editor.finished()&&cancel!=Some(stats.turns){
  match editor.needs_inserted(){
   Some(k) if cloned=>{
    let c=child.get_or_insert_with(||{let id=1000+k as u64;Child{field:Default::default(),source:h.source(row(id)),id}});
    if c.field.value().is_some(){hand_over(&mut h,c,&mut editor,&mut stats);created.push(c.id);let done=child.take().unwrap();close_child(&mut h,done)}else{prepare(&mut h,c,&mut stats)}
   }
   _=>turn(&mut h,&mut store,&mut editor,&plan,&mut created,&mut stats),
  }
  check_open(&store,&editor,&created,&removed);
 }
 if let Some(c)=child.take(){close_child(&mut h,c)}
 if !editor.finished(){
  let mut expected=check_open(&store,&editor,&created,&removed);expected.extend(held(&editor));expected.sort_unstable();
  editor.begin_close();let mut close=Stats::default();
  while !editor.terminal_is_empty(){turn(&mut h,&mut store,&mut editor,&plan,&mut created,&mut close)}
  assert!(editor.terminal_is_empty());
  let mut lost:Vec<u64>=created.iter().copied().filter(|at|!ids(&store).contains(at)).collect();lost.sort_unstable();
  assert_eq!(lost,expected,"closure retired exactly the rows the editor held");
 }
 (ids(&store),stats)
}
fn expected_ids(base:&[String],e:&Edits)->Vec<u64>{oracle(base,e).unwrap().iter().map(|name|id(name)).collect()}
fn base_ids(base:&[String])->Vec<u64>{base.iter().map(|name|id(name)).collect()}

/// 🧮️ Every valid small delta ends exactly where the independent slot oracle ends, on a vector and on a paged list.
#[test]
fn the_funded_editor_equals_the_slot_oracle_on_vec_and_paged_rows(){
 let mut seen=0usize;let mut checked=0usize;
 each_small_delta(|base,e|{
  seen+=1;if seen%7!=0||RetainedListPlan::new(e,base.len()).validate().is_err(){return}
  let(ids_base,expected)=(base_ids(base),expected_ids(base,e));
  assert_eq!(run::<Vec<Row>>(&ids_base,e,None).0,expected,"vec {base:?} {e:?}");
  assert_eq!(run::<Paged>(&ids_base,e,None).0,expected,"paged {base:?} {e:?}");
  checked+=1;
 });
 assert!(checked>100,"checked {checked}");
}

fn frozen()->Vec<(String,Vec<String>,Edits,Vec<String>)>{
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🗺️list-plan/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 law["cases"].as_array().unwrap().iter().filter(|case|case["expected"].is_array()).map(|case|{
  let base:Vec<String>=case["base"].as_array().unwrap().iter().map(|v|v.as_str().unwrap().to_string()).collect();
  let named:Vec<(usize,String)>=case["inserted"].as_array().unwrap().iter().map(|v|(v[0].as_u64().unwrap() as usize,v[1].as_str().unwrap().to_string())).collect();
  let e=Edits{removed:case["removed"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).collect(),moved:case["moved"].as_array().unwrap().iter().map(|v|(v[0].as_u64().unwrap() as usize,v[1].as_u64().unwrap() as usize)).collect(),inserted:named.iter().map(|(at,_)|*at).collect()};
  let expected:Vec<String>=case["expected"].as_array().unwrap().iter().map(|v|{let name=v.as_str().unwrap();match named.iter().position(|(_,n)|n==name){Some(k)=>format!("i{k}"),None=>{format!("b{}",base.iter().position(|b|b==name).unwrap())}}}).collect();
  (case["id"].as_str().unwrap().to_string(),base.iter().enumerate().map(|(i,_)|format!("b{i}")).collect(),e,expected)
 }).collect()
}

/// 🧫️ The frozen language-agnostic cases end in their recorded rows and survive a cancellation before every single turn.
#[test]
fn frozen_cases_end_in_their_recorded_rows_and_cancel_cleanly_at_every_turn(){
 for(name,base,e,expected)in frozen(){
  let base=base_ids(&base);let expected:Vec<u64>=expected.iter().map(|n|id(n)).collect();
  let(vec_rows,vec_stats)=run::<Vec<Row>>(&base,&e,None);assert_eq!(vec_rows,expected,"{name}");
  let(paged_rows,paged_stats)=run::<Paged>(&base,&e,None);assert_eq!(paged_rows,expected,"{name}");
  for cut in 0..vec_stats.turns{run::<Vec<Row>>(&base,&e,Some(cut));}
  for cut in 0..paged_stats.turns{run::<Paged>(&base,&e,Some(cut));}
 }
}

/// 🛑️ A sample of every small delta cancelled before every turn retires exactly the rows in flight and never duplicates or loses a surviving row.
#[test]
fn sampled_deltas_cancel_cleanly_at_every_turn(){
 let mut seen=0usize;let mut checked=0usize;
 each_small_delta(|base,e|{
  seen+=1;if seen%97!=0||RetainedListPlan::new(e,base.len()).validate().is_err(){return}
  let ids_base=base_ids(base);
  for_each_store(&ids_base,e);checked+=1;
 });
 assert!(checked>10,"checked {checked}");
}
fn for_each_store(base:&[u64],e:&Edits){
 let vec_turns=run::<Vec<Row>>(base,e,None).1.turns;for cut in 0..vec_turns{run::<Vec<Row>>(base,e,Some(cut));}
 let paged_turns=run::<Paged>(base,e,None).1.turns;for cut in 0..paged_turns{run::<Paged>(base,e,Some(cut));}
}

/// 📏️ A vector removal is one memmove turn whose quote follows the shifted bytes only; a paged removal takes one turn per shifted row; untouched leading rows add nothing to either.
#[test]
fn turns_follow_the_shifted_bytes_and_not_the_untouched_row_count(){
 let remove=|at:usize|Edits{removed:vec![at],moved:vec![],inserted:vec![]};
 let rows=|n:u64|(0..n).collect::<Vec<u64>>();
 let(small,big)=(8usize,512usize);
 let near_end=|n:usize|remove(n-2);
 let vec_small=run::<Vec<Row>>(&rows(small as u64),&near_end(small),None).1;let vec_big=run::<Vec<Row>>(&rows(big as u64),&near_end(big),None).1;
 assert_eq!(vec_small.turns,vec_big.turns);assert_eq!(vec_small.copy,vec_big.copy);
 let paged_small=run::<Paged>(&rows(small as u64),&near_end(small),None).1;let paged_big=run::<Paged>(&rows(big as u64),&near_end(big),None).1;
 assert_eq!(paged_small.turns,paged_big.turns);
 let vec_front_small=run::<Vec<Row>>(&rows(small as u64),&remove(1),None).1;let vec_front_big=run::<Vec<Row>>(&rows(big as u64),&remove(1),None).1;
 assert_eq!(vec_front_small.turns,vec_front_big.turns);
 assert_eq!(vec_front_big.copy-vec_front_small.copy,(big-small)*std::mem::size_of::<Row>());
 let paged_front_small=run::<Paged>(&rows(small as u64),&remove(1),None).1;let paged_front_big=run::<Paged>(&rows(big as u64),&remove(1),None).1;
 assert_eq!(paged_front_big.turns-paged_front_small.turns,big-small);
}

fn rows_are_clones<S:RetainedListStore<Row>>(store:&S){for at in 0..store.len(){let r=store.row(at).unwrap();assert_eq!(*r,row(r.id),"row {at} is not the clone of its source")}}
fn cloned_run<S:Build>(base:&[u64],e:&Edits,cancel:Option<usize>)->Stats{run_as::<S>(base,e,cancel,true).1}

/// 📥️ Every inserted row is a funded clone of the diff's row: each clone turn and the hand-over run on their exact grant, denied grants change nothing and the final rows equal the oracle, on a vector and on a paged list.
#[test]
fn inserted_rows_are_funded_clones_that_equal_the_oracle_on_vec_and_paged_rows(){
 let mut seen=0usize;let mut checked=0usize;
 each_small_delta(|base,e|{
  seen+=1;if seen%61!=0||RetainedListPlan::new(e,base.len()).validate().is_err(){return}
  let(ids_base,expected)=(base_ids(base),expected_ids(base,e));
  assert_eq!(run_as::<Vec<Row>>(&ids_base,e,None,true).0,expected,"vec {base:?} {e:?}");
  assert_eq!(run_as::<Paged>(&ids_base,e,None,true).0,expected,"paged {base:?} {e:?}");
  checked+=1;
 });
 assert!(checked>20,"checked {checked}");
}

/// 🧫️ The frozen cases insert genuine clones, and a cancellation before every clone turn, hand-over and edit leaves nothing owned twice and nothing leaked.
#[test]
fn frozen_cases_with_cloned_inserted_rows_cancel_cleanly_at_every_turn(){
 for(name,base,e,expected)in frozen(){
  let base=base_ids(&base);let expected:Vec<u64>=expected.iter().map(|n|id(n)).collect();
  let vec_stats=cloned_run::<Vec<Row>>(&base,&e,None);assert_eq!(run_as::<Vec<Row>>(&base,&e,None,true).0,expected,"{name}");
  let paged_stats=cloned_run::<Paged>(&base,&e,None);assert_eq!(run_as::<Paged>(&base,&e,None,true).0,expected,"{name}");
  for cut in 0..vec_stats.turns{cloned_run::<Vec<Row>>(&base,&e,Some(cut));}
  for cut in 0..paged_stats.turns{cloned_run::<Paged>(&base,&e,Some(cut));}
 }
}

/// 🧬️ A cloned inserted row equals its source field for field and is not the source's allocation.
#[test]
fn a_cloned_inserted_row_equals_its_source_and_owns_its_own_buffers(){
 let e=Edits{removed:vec![],moved:vec![],inserted:vec![1]};let base=[0u64,1,2];
 let mut h=Harness::new();let mut store=Vec::<Row>::build(&base);let plan=RetainedListPlan::new(&e,base.len());
 let mut editor=RetainedListEditor::<Row,Vec<Row>>::new(&plan).unwrap();let mut created=base.to_vec();let mut stats=Stats::default();
 while editor.needs_inserted().is_none(){turn(&mut h,&mut store,&mut editor,&plan,&mut created,&mut stats)}
 let mut c=Child{field:Default::default(),source:h.source(row(1000)),id:1000};
 while c.field.value().is_none(){prepare(&mut h,&mut c,&mut stats)}
 let source_pad=c.source.borrow().get().pad.as_ptr();
 assert_eq!(c.field.value().unwrap(),&row(1000));assert_ne!(c.field.value().unwrap().pad.as_ptr(),source_pad);
 hand_over(&mut h,&mut c,&mut editor,&mut stats);created.push(1000);close_child(&mut h,c);
 while !editor.finished(){turn(&mut h,&mut store,&mut editor,&plan,&mut created,&mut stats)}
 assert_eq!(ids(&store),vec![0,1000,1,2]);assert_eq!(store[1],row(1000));rows_are_clones(&store);
}

fn patch(label:Option<&str>,pad:Option<Vec<u64>>)->Patch{Patch{label:label.map(String::from),pad}}
fn stage_turn(h:&mut Harness,x:&mut RetainedRowPatchApply<Row,Patch>,a:&RetainedCloneSource<Patch>,o:&RetainedCloneSource<Row>,g:RetainedCloneGrant)->crate::retained::harness::Recorded{h.turn(g,1<<20,&mut|e,r,rec|if rec{x.recover_stage_into(a.borrow(),o.borrow(),4,1<<20,e,r)}else{x.stage_into(a.borrow(),o.borrow(),4,1<<20,e,r)})}
fn close_apply(h:&mut Harness,apply:&mut RetainedRowPatchApply<Row,Patch>){
 let(start,work,_)=h.native(grant(apply.begin_close_demand()),1,|e|apply.begin_close_paid(e));assert_eq!(work,1);start.result.unwrap();let mut guard=0;
 while !apply.terminal_is_empty(){guard+=1;assert!(guard<1000);let g=grant(apply.close_demand(4096).unwrap());let w=apply.close_work_demand(4096).unwrap();let r=h.turn(g,w,&mut|e,r,rec|apply.close_reply(None,4096,e,r,rec));assert!(r.result.unwrap().progress().fits(g));}
}
fn modify_case<S:Build>(rows:u64,at:usize,change:&Patch,cancel:Option<usize>)->usize{
 let base:Vec<u64>=(0..rows).collect();let mut h=Harness::new();let mut store=S::build(&base);
 let original=h.source(row(at as u64));let authored=h.source(Patch{label:change.label.clone(),pad:change.pad.clone()});
 let mut apply=RetainedRowPatchApply::<Row,Patch>::new();let mut turns=0usize;
 while !apply.staged()&&cancel.is_none_or(|cut|turns<cut){
  let g=grant(apply.stage_demand(authored.borrow(),original.borrow(),4,1<<20).unwrap());
  let denied=stage_turn(&mut h,&mut apply,&authored,&original,RetainedCloneGrant{maximum_items:0,..g});assert_eq!(denied.heap,(0,0));assert_eq!(denied.result.unwrap().progress(),Default::default());
  let r=h.turn(g,apply.stage_work_demand(authored.borrow(),original.borrow(),4,1<<20).unwrap(),&mut|e,r,rec|if rec{apply.recover_stage_into(authored.borrow(),original.borrow(),4,1<<20,e,r)}else{apply.stage_into(authored.borrow(),original.borrow(),4,1<<20,e,r)});
  assert!(r.result.unwrap().progress().fits(g));turns+=1;
 }
 while apply.staged()&&!apply.complete()&&cancel.is_none_or(|cut|turns<cut){
  let d=modify_demand(&apply).unwrap();let g=grant(d);let q=modify_work_demand(&store,at,&apply).unwrap();
  let before=(ids(&store),store.row(at).unwrap().label.clone(),store.row(at).unwrap().pad.clone());
  let capability=semio_framework_mutation_diff::testing_apply_capability;
  for denied in denials(g,d){let(r,work,heap)=h.native(denied,q,|e|modify(&mut store,at,&mut apply,capability(),e));assert_eq!((work,heap),(0,(0,0)));assert_eq!(r.result.unwrap().progress(),Default::default());assert_eq!((ids(&store),store.row(at).unwrap().label.clone(),store.row(at).unwrap().pad.clone()),before);}
  let(r,work,heap)=h.native(g,q-1,|e|modify(&mut store,at,&mut apply,capability(),e));assert_eq!((work,heap),(0,(0,0)));assert_eq!(r.result.unwrap().progress(),Default::default());
  let(r,work,heap)=h.native(g,q,|e|modify(&mut store,at,&mut apply,capability(),e));
  assert!(work<=u128::from(q));assert_eq!(heap,(0,0));assert!(r.result.unwrap().progress().fits(g));turns+=1;
 }
 if cancel.is_none(){
  assert!(apply.complete());let r=store.row(at).unwrap();
  assert_eq!(r.label,change.label.clone().unwrap_or_else(||row(at as u64).label));assert_eq!(r.pad,change.pad.clone().unwrap_or_else(||row(at as u64).pad));assert_eq!(r.id,at as u64);
  for other in (0..rows as usize).filter(|o|*o!=at){assert_eq!(*store.row(other).unwrap(),row(other as u64),"untouched row {other} changed")}
 }
 close_apply(&mut h,&mut apply);h.close_source(authored);h.close_source(original);turns
}

/// 🩹️ A funded in-place patch turn changes only the addressed row's patched fields, runs on its exact grant and Work quote, changes nothing when denied and costs the same on a vector and a paged list however many rows surround it.
#[test]
fn in_place_row_patches_equal_the_oracle_on_vec_and_paged_rows_at_every_position(){
 let changes=[patch(Some("renamed"),None),patch(None,Some(vec![7,8,9,10])),patch(Some("both"),Some(vec![1])),patch(None,None)];
 for change in &changes{
  for rows in [1u64,5,40]{for at in [0usize,rows as usize/2,rows as usize-1]{
   let vec_turns=modify_case::<Vec<Row>>(rows,at,change,None);let paged_turns=modify_case::<Paged>(rows,at,change,None);assert_eq!(vec_turns,paged_turns);
  }}
 }
 let small=modify_case::<Vec<Row>>(2,1,&changes[2],None);let big=modify_case::<Vec<Row>>(400,399,&changes[2],None);assert_eq!(small,big,"turns follow the patched fields, not the row count");
}

/// 🛑️ Cancelling a modification before every turn closes the staged patch and both original sources and leaves the list a valid row set.
#[test]
fn in_place_row_patches_cancel_cleanly_at_every_turn(){
 let change=patch(Some("renamed"),Some(vec![4,4]));
 let full=modify_case::<Vec<Row>>(6,3,&change,None);
 for cut in 0..full{modify_case::<Vec<Row>>(6,3,&change,Some(cut));modify_case::<Paged>(6,3,&change,Some(cut));}
}


#[derive(semio_framework_value::RetireOwned)]
struct Held{id:u64,alias:Option<RetainedCloneSource<u64>>}
trait BuildHeld:RetainedListStore<Held>+Sized{fn build(h:&mut Harness,ids:&[u64])->Self;}
impl BuildHeld for Vec<Held>{fn build(h:&mut Harness,ids:&[u64])->Self{ids.iter().map(|&id|Held{id,alias:Some(h.source(id))}).collect()}}
impl BuildHeld for PagedList<Held,{usize::MAX}>{fn build(h:&mut Harness,ids:&[u64])->Self{let mut list=Self::new();for &id in ids{list.push(Held{id,alias:Some(h.source(id))})}list}}
#[derive(Default,Clone,Copy,Debug,PartialEq,Eq)]
struct Loans{turns:usize}
fn held_ids<S:RetainedListStore<Held>>(store:&S)->Vec<u64>{(0..store.len()).map(|at|store.row(at).unwrap().id).collect()}
fn close_survivors<S:RetainedListStore<Held>>(h:&mut Harness,store:&mut S){
 for at in 0..store.len(){let(row,_)=store.row_mut_step(at,u64::MAX).unwrap();if let Some(alias)=row.unwrap().alias.take(){h.close_source(alias)}}
}
fn loaned_turn<S:RetainedListStore<Held>>(h:&mut Harness,store:&mut S,editor:&mut RetainedListEditor<Held,S>,plan:&RetainedListPlan<'_,Edits>,loans:&mut Loans){
 if let Some(k)=editor.needs_inserted(){let id=1000+k as u64;let alias=Some(h.source(id));editor.stage_inserted(Held{id,alias}).ok().unwrap()}
 let d=editor.demand(&*store,plan,BODY).unwrap();let q=editor.work_demand(&*store,plan,BODY).unwrap();let g=grant(d);
 assert!(!editor.requires_original_birth(),"the fixture owns no original Birth");
 let mut denials=vec![RetainedCloneGrant{maximum_items:0,..g}];
 if d.copy_bytes>0{denials.push(RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-1,..g})}
 let before=(held_ids(&*store),editor.held().map(|row|row.id).collect::<Vec<_>>());
 let mut stage=Harness::stock();stage.maximum_depth=stage.maximum_depth.max(g.maximum_depth);
 h.with_original_close(stage,|h,loan|{
  for denied in denials{
   let r=h.turn(denied,q,&mut |e,r,rec|editor.advance(store,plan,BODY,Some(&mut *loan),e,r,rec));
   assert_eq!(r.work,0);assert_eq!(r.heap,(0,0));assert_eq!(r.result.unwrap().progress(),Default::default());
   assert_eq!((held_ids(&*store),editor.held().map(|row|row.id).collect::<Vec<_>>()),before);
  }
  let r=h.turn(g,q,&mut |e,r,rec|editor.advance(store,plan,BODY,Some(&mut *loan),e,r,rec));
  assert!(r.work<=u128::from(q));r.result.unwrap();
 });
 assert!(editor.settled(),"a recorded turn leaves no original action behind");
 loans.turns+=1;assert!(loans.turns<20_000,"list editor stalled");
}
fn loaned_run<S:BuildHeld>(base:&[u64],e:&Edits,cancel:Option<usize>)->(Vec<u64>,Loans){
 let mut h=Harness::new();let mut store=S::build(&mut h,base);let plan=RetainedListPlan::new(e,base.len());
 let mut editor=RetainedListEditor::<Held,S>::new(&plan).unwrap();let mut loans=Loans::default();
 while !editor.finished()&&cancel!=Some(loans.turns){loaned_turn(&mut h,&mut store,&mut editor,&plan,&mut loans)}
 if !editor.finished(){editor.begin_close();let mut close=Loans::default();while !editor.terminal_is_empty(){loaned_turn(&mut h,&mut store,&mut editor,&plan,&mut close)}}
 let rows=held_ids(&store);close_survivors(&mut h,&mut store);(rows,loans)
}

/// 🪢️ A row holding an original source alias retires through the reply-routed editor under a real original close loan: every turn runs on its exact grant, denied grants change nothing, no turn leaves an original action behind, and a cancellation before every turn closes every alias the editor holds.
#[test]
fn alias_rows_retire_under_the_original_close_loan_and_cancel_cleanly_at_every_turn(){
 for(name,base,e,expected)in frozen(){
  let base=base_ids(&base);let expected:Vec<u64>=expected.iter().map(|n|id(n)).collect();
  let(vec_rows,vec_loans)=loaned_run::<Vec<Held>>(&base,&e,None);assert_eq!(vec_rows,expected,"{name}");
  let(paged_rows,paged_loans)=loaned_run::<PagedList<Held,{usize::MAX}>>(&base,&e,None);assert_eq!(paged_rows,expected,"{name}");
  for cut in 0..vec_loans.turns{loaned_run::<Vec<Held>>(&base,&e,Some(cut));}
  for cut in 0..paged_loans.turns{loaned_run::<PagedList<Held,{usize::MAX}>>(&base,&e,Some(cut));}
 }
}
#[path="../🔀️diff/🧪️tests/🦀️.rs"] mod diff_laws;
