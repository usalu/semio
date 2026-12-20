//! 🪆️ A row patch whose field is itself a list delta applies through a funded child: the post state equals the cold algebra and the language-agnostic fixture, a one-short grant changes nothing, a refusal is raised before any write, and a cancellation before every turn leaks nothing, on `Vec` and `PagedList` rows.
use super::*;

#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned,semio_framework_value::RetainedClone)]
struct Outer{id:u64,label:String,items:Vec<Row>}
#[derive(Clone,Default,Debug,PartialEq,semio_framework_value::RetireOwned)]
struct OuterPatch{label:Option<String>,items:Option<VecDelta>}
type PagedOuter=PagedList<Outer,{usize::MAX}>;
struct OuterKey;
impl KeyOf<Outer> for OuterKey{type Key=u64;fn key_of(row:&Outer)->u64{row.id}}
impl RowPatch<Outer> for OuterPatch{
 fn commit_into(&self,row:&mut Outer,capability:ApplyCapability)->Result<(),MutationApplyError>{
  if let Some(label)=&self.label{row.label=label.clone()}
  if let Some(delta)=&self.items{row.items=delta.commit_onto(&row.items,capability).map_err(|error|error.under(["items"]))?}
  Ok(())
 }
 fn absorb(&mut self,later:Self){if later.label.is_some(){self.label=later.label}if later.items.is_some(){self.items=later.items}}
 fn inverse(&self,row:&Outer)->Self{OuterPatch{label:self.label.as_ref().map(|_|row.label.clone()),items:self.items.as_ref().map(|delta|delta.inverse(&row.items))}}
 fn is_empty(&self)->bool{self.label.is_none()&&self.items.is_none()}
}
impl RetainedKeyBytes for Outer{fn key_len(&self)->usize{self.id.key_len()}fn key_byte(&self,at:usize)->u8{self.id.key_byte(at)}}
crate::retained_empty_option_patch!(OuterPatch{label,items});
crate::retained_row_patch!(pub outer_fields for OuterPatch=>Outer{label:String} nested{items:VecDelta=>Row,Vec<Row>});
list_delta!{#[derive(semio_framework_value::RetireOwned)] OuterVecDelta{removal:OuterVecRemoval,insertion:OuterVecInsertion,relocation:OuterVecRelocation,modification:OuterVecModification,row:Outer,patch:OuterPatch,list:Vec<Outer>,key:u64 = by OuterKey,native}}
list_delta!{#[derive(semio_framework_value::RetireOwned)] OuterPagedDelta{removal:OuterPagedRemoval,insertion:OuterPagedInsertion,relocation:OuterPagedRelocation,modification:OuterPagedModification,row:Outer,patch:OuterPatch,list:PagedOuter,key:u64 = by OuterKey,native}}
crate::retained_list_diff_fragment!(OuterVecDelta,Outer,Vec<Outer>);
crate::retained_list_diff_fragment!(OuterPagedDelta,Outer,PagedOuter);

fn outer(id:u64,items:&[u64])->Outer{Outer{id,label:format!("outer {id}"),items:items.iter().map(|&item|row(item)).collect()}}
trait OuterStore:RetainedListStore<Outer,Cursor:Send+'static>+RetireOwned+Send+Sync+Sized+'static{fn build(base:&[Outer])->Self;}
impl OuterStore for Vec<Outer>{fn build(base:&[Outer])->Self{base.to_vec()}}
impl OuterStore for PagedOuter{fn build(base:&[Outer])->Self{let mut list=PagedOuter::new();for row in base{list.push(row.clone())}list}}
type Entry=(u64,Option<String>,Option<VecDelta>);
trait OuterDelta<S:OuterStore>:ListDeltaView<Row=Outer,Patch=OuterPatch,Key=u64>+RetainedDiffFragment<S>+Clone+std::fmt::Debug{
 fn raw(removed:&[(u64,usize)],moved:&[(u64,usize,usize)],inserted:Vec<(usize,Outer)>,modified:Vec<Entry>)->Self;
 fn cold(&self,base:&[Outer])->Result<Vec<Outer>,MutationApplyError>;
}
macro_rules! outer_delta{($delta:ident,$removal:ident,$insertion:ident,$relocation:ident,$modification:ident,$store:ty)=>{
 impl OuterDelta<$store> for $delta{
  fn raw(removed:&[(u64,usize)],moved:&[(u64,usize,usize)],inserted:Vec<(usize,Outer)>,modified:Vec<Entry>)->Self{
   $delta{removed:removed.iter().map(|&(id,index)|$removal{id,index}).collect(),moved:moved.iter().map(|&(id,from,to)|$relocation{id,from,to}).collect(),inserted:inserted.into_iter().map(|(index,row)|$insertion{index,row}).collect(),modified:modified.into_iter().map(|(id,label,items)|$modification{id,patch:OuterPatch{label,items}}).collect()}
  }
  fn cold(&self,base:&[Outer])->Result<Vec<Outer>,MutationApplyError>{let list=<$store as OuterStore>::build(base);self.commit_onto(&list,semio_framework_mutation_diff::testing_apply_capability()).map(|list|list_rows(&list))}
 }
}}
outer_delta!(OuterVecDelta,OuterVecRemoval,OuterVecInsertion,OuterVecRelocation,OuterVecModification,Vec<Outer>);
outer_delta!(OuterPagedDelta,OuterPagedRemoval,OuterPagedInsertion,OuterPagedRelocation,OuterPagedModification,PagedOuter);
fn list_rows<S:RetainedListStore<Outer>>(store:&S)->Vec<Outer>{(0..store.len()).map(|at|store.row(at).unwrap().clone()).collect()}

fn numbers(value:&serde_json::Value)->Vec<u64>{value.as_array().map_or_else(Vec::new,|list|list.iter().map(|item|item.as_u64().unwrap()).collect())}
fn inner_delta(value:&serde_json::Value)->VecDelta{
 let pairs=|key:&str|value[key].as_array().map_or_else(Vec::new,|list|list.iter().map(|pair|(pair[0].as_u64().unwrap(),pair[1].as_u64().unwrap() as usize)).collect::<Vec<_>>());
 let moved:Vec<(u64,usize,usize)>=value["moved"].as_array().map_or_else(Vec::new,|list|list.iter().map(|triple|(triple[0].as_u64().unwrap(),triple[1].as_u64().unwrap() as usize,triple[2].as_u64().unwrap() as usize)).collect());
 let inserted:Vec<(usize,u64)>=value["inserted"].as_array().map_or_else(Vec::new,|list|list.iter().map(|pair|(pair[0].as_u64().unwrap() as usize,pair[1].as_u64().unwrap())).collect());
 let modified:Vec<(u64,Patch)>=value["modified"].as_array().map_or_else(Vec::new,|list|list.iter().map(|pair|(pair[0].as_u64().unwrap(),patch(Some(pair[1].as_str().unwrap()),None))).collect());
 let _=numbers;
 <VecDelta as Delta<Vec<Row>>>::raw(&pairs("removed"),&moved,&inserted,&modified)
}
fn outer_delta_of<S:OuterStore,D:OuterDelta<S>>(value:&serde_json::Value)->D{
 let removed:Vec<(u64,usize)>=value["removed"].as_array().map_or_else(Vec::new,|list|list.iter().map(|pair|(pair[0].as_u64().unwrap(),pair[1].as_u64().unwrap() as usize)).collect());
 let moved:Vec<(u64,usize,usize)>=value["moved"].as_array().map_or_else(Vec::new,|list|list.iter().map(|triple|(triple[0].as_u64().unwrap(),triple[1].as_u64().unwrap() as usize,triple[2].as_u64().unwrap() as usize)).collect());
 let inserted:Vec<(usize,Outer)>=value["inserted"].as_array().map_or_else(Vec::new,|list|list.iter().map(|pair|{let spec=&pair[1];(pair[0].as_u64().unwrap() as usize,outer(spec[0].as_u64().unwrap(),&numbers(&spec[1])))}).collect());
 let modified:Vec<Entry>=value["modified"].as_array().map_or_else(Vec::new,|list|list.iter().map(|entry|(entry["id"].as_u64().unwrap(),entry["label"].as_str().map(String::from),entry.get("items").map(inner_delta))).collect());
 D::raw(&removed,&moved,inserted,modified)
}
fn base_rows(value:&serde_json::Value)->Vec<Outer>{value.as_array().unwrap().iter().map(|entry|outer(entry[0].as_u64().unwrap(),&numbers(&entry[1]))).collect()}
fn shape(rows:&[Outer])->serde_json::Value{serde_json::Value::Array(rows.iter().map(|row|serde_json::json!([row.id,row.label,row.items.iter().map(|item|serde_json::json!([item.id,item.label])).collect::<Vec<_>>()])).collect())}

trait Store:RetireOwned+Send+Sync+Sized+'static{type Base;fn build(base:&Self::Base)->Self;fn shape(&self)->serde_json::Value;}
fn items_shape(items:&[Row])->serde_json::Value{serde_json::Value::Array(items.iter().map(|item|serde_json::json!([item.id,item.label])).collect())}
impl Store for Vec<Outer>{type Base=Vec<Outer>;fn build(base:&Vec<Outer>)->Self{base.clone()}fn shape(&self)->serde_json::Value{shape(self)}}
impl Store for PagedOuter{type Base=Vec<Outer>;fn build(base:&Vec<Outer>)->Self{<PagedOuter as OuterStore>::build(base)}fn shape(&self)->serde_json::Value{shape(&list_rows(self))}}
#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
struct Holder{label:String,items:Vec<Row>}
#[derive(Clone,Default,Debug,PartialEq,semio_framework_value::RetireOwned)]
struct HolderPatch{label:Option<String>,items:Option<VecDelta>}
crate::retained_empty_option_patch!(HolderPatch{label,items});
crate::retained_row_patch!(pub holder_fields for HolderPatch=>Holder{label:String} nested{items:VecDelta=>Row,Vec<Row>});
impl RetainedDiffFragment<Holder> for HolderPatch{type FragmentApply=crate::retained::RetainedPatchDiffApply<Holder,HolderPatch>;}
impl Store for Holder{type Base=Holder;fn build(base:&Holder)->Self{base.clone()}fn shape(&self)->serde_json::Value{serde_json::json!([self.label,items_shape(&self.items)])}}
trait Case<S:Store>:RetainedDiffFragment<S>+Clone+std::fmt::Debug{fn cold(&self,base:&S::Base)->Result<S,MutationApplyError>;}
impl Case<Vec<Outer>> for OuterVecDelta{fn cold(&self,base:&Vec<Outer>)->Result<Vec<Outer>,MutationApplyError>{OuterDelta::<Vec<Outer>>::cold(self,base)}}
impl Case<PagedOuter> for OuterPagedDelta{fn cold(&self,base:&Vec<Outer>)->Result<PagedOuter,MutationApplyError>{OuterDelta::<PagedOuter>::cold(self,base).map(|rows|<PagedOuter as OuterStore>::build(&rows))}}
impl Case<Holder> for HolderPatch{fn cold(&self,base:&Holder)->Result<Holder,MutationApplyError>{let mut holder=base.clone();RowPatch::commit_into(self,&mut holder,semio_framework_mutation_diff::testing_apply_capability())?;Ok(holder)}}
impl RowPatch<Holder> for HolderPatch{
 fn commit_into(&self,row:&mut Holder,capability:ApplyCapability)->Result<(),MutationApplyError>{if let Some(label)=&self.label{row.label=label.clone()}if let Some(delta)=&self.items{row.items=delta.commit_onto(&row.items,capability).map_err(|error|error.under(["items"]))?}Ok(())}
 fn absorb(&mut self,later:Self){if later.label.is_some(){self.label=later.label}if later.items.is_some(){self.items=later.items}}
 fn inverse(&self,row:&Holder)->Self{HolderPatch{label:self.label.as_ref().map(|_|row.label.clone()),items:self.items.as_ref().map(|delta|delta.inverse(&row.items))}}
 fn is_empty(&self)->bool{self.label.is_none()&&self.items.is_none()}
}

fn nest_preflight<S:Store,D:Case<S>>(owner:&mut Owner<S,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,g:RetainedCloneGrant,receiving:&mut NativeDecodeControl<'_>)->RetainedDiffPreflightStep{
 drive_reply::<RetainedDiffPreflightStep,OriginalRetirementFailure>(g,WIDE,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_,RetainedDiffPreflightStep>,recover|if recover{recover_preflight_retained_diff_into(owner,diff,original,post,BODY,WIDE,effect,receiving,reply)}else{preflight_retained_diff_into(owner,diff,original,post,BODY,WIDE,effect,receiving,reply)}).result.unwrap()
}
fn nest_commit<S:Store,D:Case<S>>(owner:&mut Owner<S,D>,diff:RetainedCloneRef<'_,D>,original:RetainedCloneRef<'_,S>,post:&mut PostFixture<S>,g:RetainedCloneGrant)->Result<RetainedCloneStep,OriginalRetirementFailure>{
 if !owner.commit_requires_reply() && !owner.commit_requires_original_control() {
  return drive(g,WIDE,|effect|semio_framework_value::RetainedWorkPoll::Complete(crate::retained::commit_retained_diff(owner,diff,original,&mut *post,effect))).result;
 }
 let(target,handback)=post.access(PagedOneItemPostMode::Mutable).unwrap().mutable_with_handback().unwrap();let mut handback=handback;
 drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,WIDE,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_>,recover|owner.commit_handback_into(diff,original,target,handback.take(),None,BODY,WIDE,effect,reply,recover)).result
}
fn nest_close<S:Store,D:Case<S>>(owner:&mut Owner<S,D>){owner.begin_close();let mut turns=0;while !owner.terminal_is_empty(){turns+=1;assert!(turns<4_000,"nested close stalled on {:?}",owner.close_demand(4096));let g=grant(owner.close_demand(4096).unwrap());let step=drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,WIDE,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_>,recover|if recover{owner.recover_close_into(4096,effect,reply)}else{owner.close_into(4096,effect,reply)}).result.unwrap();assert!(step.progress().fits(g));}}

struct Run{shape:serde_json::Value,refusal:Option<(String,String)>,turns:usize}
fn nest_run<S:Store,D:Case<S>>(base:&S::Base,delta:&D,cancel:Option<usize>)->Run{
 let diff=source(delta.clone());let before=source(S::build(base));let mut post=PostFixture::new(S::build(base));
 let(mut owner,_)=begin_retained_diff::<S,D>(grant(retained_diff_birth_demand::<S,D>()),&mut None).unwrap().unwrap();
 let mut callback=|_:NativeDecodeProgress|true;let mut receiving=NativeDecodeControl::new(1<<24,&mut callback);
 let mut turns=0usize;let mut admitted=false;let mut refusal=None;
 loop{
  if cancel==Some(turns){break}
  turns+=1;assert!(turns<400_000,"nested diff apply stalled");
  let d=owner.preflight_demand(diff.borrow(),before.borrow(),post.borrow(),BODY,WIDE).unwrap();let g=grant(d);
  for denied in denials(g,d){let step=nest_preflight(&mut owner,diff.borrow(),before.borrow(),post.borrow(),denied,&mut receiving);assert_eq!(step.progress(),Default::default());assert_eq!(owner.preflight_demand(diff.borrow(),before.borrow(),post.borrow(),BODY,WIDE).unwrap(),d);}
  match nest_preflight(&mut owner,diff.borrow(),before.borrow(),post.borrow(),g,&mut receiving){
   RetainedDiffPreflightStep::Progress(p)=>assert!(p.fits(g)),
   RetainedDiffPreflightStep::Admitted(p,messages)=>{assert!(p.fits(g));drain(messages);admitted=true;break}
   RetainedDiffPreflightStep::Refused(p,messages)=>{assert!(p.fits(g));if let Some(first)=messages.first(){refusal=Some((first.code.0.clone(),first.message.clone()))}else{refusal=Some((String::new(),String::new()))}drain(messages);break}
  }
 }
 if admitted{
  loop{
   if cancel==Some(turns){break}
   turns+=1;assert!(turns<400_000,"nested diff apply stalled");
   let d=owner.commit_demand(diff.borrow(),before.borrow(),post.mutable_read(),BODY).unwrap();let g=grant(d);
   let snapshot=post.shape();
   for denied in denials(g,d){let step=nest_commit(&mut owner,diff.borrow(),before.borrow(),&mut post,denied).unwrap();assert_eq!(step.progress(),Default::default());assert_eq!(post.shape(),snapshot);assert_eq!(owner.commit_demand(diff.borrow(),before.borrow(),post.mutable_read(),BODY).unwrap(),d);}
   let step=nest_commit(&mut owner,diff.borrow(),before.borrow(),&mut post,g).unwrap();assert!(step.progress().fits(g));
   if matches!(step,RetainedCloneStep::Complete(_)){break}
  }
 }
 nest_close(&mut owner);let(_,heap)=observe(||drop(owner));assert_eq!(heap,(0,0));
 let list=post.into_inner();let shape=list.shape();drain(list);drop(diff);drop(before);
 Run{shape,refusal,turns}
}

fn fixture()->serde_json::Value{serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()}
fn judge<S:Store,D:Case<S>>(name:&str,case:&serde_json::Value,base:&S::Base,delta:&D,cancelled:bool){
 let outcome=nest_run::<S,D>(base,delta,None);let untouched=S::build(base).shape();
 match delta.cold(base){
  Ok(expected)=>{assert!(outcome.refusal.is_none(),"{name}: refused {:?}",outcome.refusal);assert_eq!(outcome.shape,expected.shape(),"{name}: funded equals cold");assert_eq!(outcome.shape,case["expect"],"{name}: funded equals the fixture");}
  Err(error)=>{let(code,message)=outcome.refusal.clone().unwrap_or_else(||panic!("{name}: admitted but cold refused {error:?}"));let expected=case["refusal"].as_array().unwrap();assert_eq!((code.as_str(),message.as_str()),(error.code.as_str(),error.message.as_str()),"{name}: refusal equals cold");assert_eq!((code.as_str(),message.as_str()),(expected[0].as_str().unwrap(),expected[1].as_str().unwrap()),"{name}: refusal equals the fixture");assert_eq!(outcome.shape,untouched,"{name}: a refusal leaves the store untouched")}
 }
 if cancelled{for cancel in 0..outcome.turns{nest_run::<S,D>(base,delta,Some(cancel));}}
}
fn law<S:OuterStore+Store<Base=Vec<Outer>>,D:OuterDelta<S>+Case<S>>(cancelled:bool){
 for case in fixture()["cases"].as_array().unwrap(){let base=base_rows(&case["base"]);let delta:D=outer_delta_of::<S,D>(&case["delta"]);judge::<S,D>(case["name"].as_str().unwrap(),case,&base,&delta,cancelled)}
}
fn holder_law(cancelled:bool){
 for case in fixture()["holder"].as_array().unwrap(){
  let base=Holder{label:"holder".into(),items:numbers(&case["base"]).iter().map(|&id|row(id)).collect()};
  let delta=HolderPatch{label:case["delta"]["label"].as_str().map(String::from),items:case["delta"].get("items").map(inner_delta)};
  judge::<Holder,HolderPatch>(case["name"].as_str().unwrap(),case,&base,&delta,cancelled)
 }
}

/// 🪆️ Every fixture case, nested insert, removal, move, modification, nested deltas on moved and inserted rows and the refusals, ends in the cold algebra's rows on a vector and a paged list, with one-short grants changing nothing.
#[test]
fn nested_list_deltas_equal_the_cold_algebra_and_the_fixture_on_vec_and_paged_rows(){law::<Vec<Outer>,OuterVecDelta>(false);law::<PagedOuter,OuterPagedDelta>(false);holder_law(false)}

/// 🛑️ A cancellation before every preflight, commit and close turn of every nested case leaks nothing.
#[test]
fn nested_list_deltas_cancel_cleanly_before_every_turn_on_vec_and_paged_rows(){law::<Vec<Outer>,OuterVecDelta>(true);law::<PagedOuter,OuterPagedDelta>(true);holder_law(true)}
