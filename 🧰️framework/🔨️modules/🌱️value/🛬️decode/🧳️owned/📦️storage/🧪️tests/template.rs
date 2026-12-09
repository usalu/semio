//! 🧪️ Real native template prefixes remain untyped through paid cancellation and exact Work recovery.
use crate::*;
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
use std::{mem::{ManuallyDrop,MaybeUninit,size_of},sync::atomic::{AtomicUsize,Ordering}};
static DROPS:AtomicUsize=AtomicUsize::new(0);
struct Header{body:[u8;8192],empty:Option<String>}
impl Drop for Header{fn drop(&mut self){assert!(self.empty.is_none());DROPS.fetch_add(1,Ordering::SeqCst);}}
unsafe fn template(target:*mut MaybeUninit<Header>,offset:usize,count:usize){const EMPTY:ManuallyDrop<Header>=ManuallyDrop::new(Header{body:[7;8192],empty:None});let source=&EMPTY;unsafe{std::ptr::copy_nonoverlapping((source as*const ManuallyDrop<Header>).cast::<MaybeUninit<u8>>().add(offset),target.cast::<MaybeUninit<u8>>().add(offset),count)}}
unsafe fn other_template(target:*mut MaybeUninit<Header>,offset:usize,count:usize){const EMPTY:ManuallyDrop<Header>=ManuallyDrop::new(Header{body:[9;8192],empty:None});let source=&EMPTY;unsafe{std::ptr::copy_nonoverlapping((source as*const ManuallyDrop<Header>).cast::<MaybeUninit<u8>>().add(offset),target.cast::<MaybeUninit<u8>>().add(offset),count)}}
fn grant(d:RetirementDemand)->RetainedCloneGrant{assert!(d.copy_bytes<=4096);RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn run(bank:&mut EffectBank,g:RetainedCloneGrant,work:u64,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome)->RetainedWorkOutcome{
 let((poll,actual),heap)=observe(||bank.run(g,work,|effect|RetainedWorkPoll::Complete(operation(effect))));let RetainedWorkPoll::Complete(turn)=poll else{panic!("native template leaf is synchronous")};let p=turn.result.as_ref().map(|step|step.progress()).unwrap_or_else(|error|error.retained_progress());assert!(p.fits(g));if let Some(actual)=actual{assert_eq!(actual,heap.0)}assert_eq!(heap,(p.retained_capacity_bytes,p.released_bytes));let _=bank.take_admitted();bank.post(p,g,heap);turn
}
fn complete(poll:RetainedWorkPoll)->RetainedWorkOutcome{match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>panic!("native leaf remained pending")}}
#[test]fn native_cold_template_has_bounded_prefixes_original_work_and_untyped_cancel(){
 let law:serde_json::Value=serde_json::from_str(include_str!("template.json")).unwrap();DROPS.store(0,Ordering::SeqCst);let native=unsafe{NativeSeedTemplate::new("test.template.header",template)};let foreign_template=unsafe{NativeSeedTemplate::new("test.template.header-other",other_template)};
 for cut in law["cancellationCuts"].as_array().unwrap(){let mut bank=EffectBank::new(Wallet::from_profile(&law["stock"]));let mut foreign=EffectBank::new(Wallet::from_profile(&law["stock"]));let mut owner=NativeOwnedStorage::<Header>::empty();let g=grant(NativeOwnedStorage::<Header>::reserve_demand());run(&mut bank,g,1,|effect|complete(owner.reserve_empty(effect))).result.unwrap();let address=owner.address();
  for _ in 0..cut.as_u64().unwrap(){let d=owner.template_seed_demand(native).unwrap();let g=grant(d);let before=owner.seeded_bytes();let denied=run(&mut bank,g,0,|effect|owner.initialize_template(native,effect));assert_eq!(denied.work,0);assert_eq!(owner.seeded_bytes(),before);assert!(owner.get().is_none());run(&mut bank,g,1,|effect|owner.initialize_template(native,effect)).result.unwrap();assert_eq!(owner.address(),address);assert!(!owner.initialized());assert!(owner.get().is_none());assert!(unsafe{owner.uninitialized_ptr()}.is_none());}
  if cut.as_u64().unwrap()!=0{let before=owner.seeded_bytes();let g=grant(owner.template_seed_demand(native).unwrap());if cfg!(debug_assertions){let denied=run(&mut bank,g,1,|effect|owner.initialize_template(foreign_template,effect));assert!(denied.result.is_err());assert_eq!(denied.work,0);assert_eq!(owner.seeded_bytes(),before);assert_eq!(owner.address(),address);}let g=grant(owner.release_demand());let mut calls=0;let denied=run(&mut bank,g,1,|effect|complete(owner.initialize_seed(effect,||{calls+=1;Ok(Header{body:[0;8192],empty:None})})));assert!(denied.result.is_err());assert_eq!(denied.work,0);assert_eq!(calls,0);}
  let g=grant(owner.release_demand());run(&mut bank,g,1,|effect|owner.release(effect)).result.unwrap();assert!(owner.terminal_is_empty());assert_eq!(DROPS.load(Ordering::SeqCst),law["partialDestructorCalls"].as_u64().unwrap()as usize);
 }
 let mut bank=EffectBank::new(Wallet::from_profile(&law["stock"]));let mut owner=NativeOwnedStorage::<Header>::empty();let g=grant(NativeOwnedStorage::<Header>::reserve_demand());run(&mut bank,g,1,|effect|complete(owner.reserve_empty(effect))).result.unwrap();let address=owner.address();for _ in 0..32{if owner.initialized(){break}let g=grant(owner.template_seed_demand(native).unwrap());run(&mut bank,g,1,|effect|owner.initialize_template(native,effect)).result.unwrap();}assert!(owner.initialized());assert_eq!(owner.get().unwrap().body,[7;8192]);assert_eq!(owner.address(),address);let mut output=None;let g=grant(NativeOwnedStorage::<Header>::box_demand());run(&mut bank,g,1,|effect|complete(owner.take_box_into(&mut output,effect))).result.unwrap();assert!(owner.terminal_is_empty());assert_eq!(output.as_ref().unwrap().as_ref()as*const Header as usize,address.unwrap());let d=RetirementDemand{copy_bytes:size_of::<Option<Box<Header>>>(),release_bytes:size_of::<Header>(),depth:1,..Default::default()};run(&mut bank,grant(d),1,|effect|{assert!(effect.performed(1).unwrap());drop(output.take());RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}}).result.unwrap();assert_eq!(DROPS.load(Ordering::SeqCst),law["completeDestructorCalls"].as_u64().unwrap()as usize);
}

static FIELD_DROPS:AtomicUsize=AtomicUsize::new(0);
struct InteriorHeader{flag:AtomicUsize,body:[u8;8192],empty:Option<String>}
impl Drop for InteriorHeader{fn drop(&mut self){assert!(self.empty.is_none());FIELD_DROPS.fetch_add(1,Ordering::SeqCst);}}
unsafe fn field_size(_: *mut MaybeUninit<InteriorHeader>,index:usize)->Option<usize>{match index{0=>Some(size_of::<AtomicUsize>()),1..=8=>Some(1024),9=>Some(size_of::<Option<String>>()),_=>None}}
unsafe fn field_write<const SUBSET:bool>(target:*mut MaybeUninit<InteriorHeader>,index:usize)->bool{let target=target.cast::<InteriorHeader>();unsafe{match index{0=>std::ptr::addr_of_mut!((*target).flag).write(AtomicUsize::new(usize::from(SUBSET))),1..=8=>std::ptr::write_bytes(std::ptr::addr_of_mut!((*target).body).cast::<u8>().add((index-1)*1024),7,1024),9=>std::ptr::addr_of_mut!((*target).empty).write(None),_=>return false}}true}
#[test]fn native_field_seed_handles_interior_mutability_without_a_whole_seed(){
 let law:serde_json::Value=serde_json::from_str(include_str!("template.json")).unwrap();FIELD_DROPS.store(0,Ordering::SeqCst);let native=unsafe{NativeSeedTemplate::fields("test.template.interior-header",10,field_size,field_write::<true>)};let other=unsafe{NativeSeedTemplate::fields("test.template.interior-header-other",10,field_size,field_write::<false>)};
 for cut in law["fieldPlan"]["cancellationCuts"].as_array().unwrap(){let mut bank=EffectBank::new(Wallet::from_profile(&law["stock"]));let mut owner=NativeOwnedStorage::<InteriorHeader>::empty();let g=grant(NativeOwnedStorage::<InteriorHeader>::reserve_demand());run(&mut bank,g,1,|effect|complete(owner.reserve_empty(effect))).result.unwrap();let mut other_bank=EffectBank::new(Wallet::from_profile(&law["stock"]));for part in 0..cut.as_u64().unwrap(){let g=grant(owner.template_seed_demand(native).unwrap());let funding=if part%law["fieldPlan"]["worksAcrossParts"].as_u64().unwrap()==0{&mut bank}else{&mut other_bank};run(funding,g,1,|effect|owner.initialize_template(native,effect)).result.unwrap();assert!(owner.get().is_none());assert!(unsafe{owner.uninitialized_ptr()}.is_none());}if cut.as_u64().unwrap()!=0{assert!(owner.template_seed_demand(other).is_err());}let g=grant(owner.release_demand());run(&mut other_bank,g,1,|effect|owner.release(effect)).result.unwrap();assert!(owner.terminal_is_empty());assert_eq!(FIELD_DROPS.load(Ordering::SeqCst),0);}
 let mut bank=EffectBank::new(Wallet::from_profile(&law["stock"]));let mut owner=NativeOwnedStorage::<InteriorHeader>::empty();let g=grant(NativeOwnedStorage::<InteriorHeader>::reserve_demand());run(&mut bank,g,1,|effect|complete(owner.reserve_empty(effect))).result.unwrap();for step in 0..law["fieldPlan"]["parts"].as_u64().unwrap(){assert!(owner.get().is_none());let g=grant(owner.template_seed_demand(native).unwrap());let before=owner.seeded_bytes();let denied=run(&mut bank,RetainedCloneGrant{maximum_copy_bytes:0,..g},1,|effect|owner.initialize_template(native,effect));assert_eq!(denied.work,0);assert_eq!(owner.seeded_bytes(),before);let denied=run(&mut bank,g,0,|effect|owner.initialize_template(native,effect));assert_eq!(denied.work,0);assert_eq!(owner.seeded_bytes(),before);run(&mut bank,g,1,|effect|owner.initialize_template(native,effect)).result.unwrap();assert_eq!(owner.initialized(),step+1==law["fieldPlan"]["parts"].as_u64().unwrap());}assert_eq!(owner.get().unwrap().flag.load(Ordering::SeqCst),1);assert_eq!(owner.get().unwrap().body,[7;8192]);let mut output=None;let g=grant(NativeOwnedStorage::<InteriorHeader>::box_demand());run(&mut bank,g,1,|effect|complete(owner.take_box_into(&mut output,effect))).result.unwrap();let d=RetirementDemand{copy_bytes:size_of::<Option<Box<InteriorHeader>>>(),release_bytes:size_of::<InteriorHeader>(),depth:1,..Default::default()};run(&mut bank,grant(d),1,|effect|{assert!(effect.performed(1).unwrap());drop(output.take());RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}}).result.unwrap();assert_eq!(FIELD_DROPS.load(Ordering::SeqCst),1);
}

unsafe fn field_size_other(_: *mut MaybeUninit<InteriorHeader>,index:usize)->Option<usize>{match index{0=>Some(size_of::<AtomicUsize>()),1..=8=>Some(512),9=>Some(size_of::<Option<String>>()),_=>None}}
unsafe fn field_write_twin(target:*mut MaybeUninit<InteriorHeader>,index:usize)->bool{unsafe{field_write::<true>(target,index)}}
fn partly_seeded()->(EffectBank,NativeOwnedStorage<InteriorHeader>,NativeSeedTemplate<InteriorHeader>){
 let law:serde_json::Value=serde_json::from_str(include_str!("template.json")).unwrap();let native=unsafe{NativeSeedTemplate::fields("test.template.interior-header",10,field_size,field_write::<true>)};let mut bank=EffectBank::new(Wallet::from_profile(&law["stock"]));let mut owner=NativeOwnedStorage::<InteriorHeader>::empty();let g=grant(NativeOwnedStorage::<InteriorHeader>::reserve_demand());run(&mut bank,g,1,|effect|complete(owner.reserve_empty(effect))).result.unwrap();
 for _ in 0..3{let g=grant(owner.template_seed_demand(native).unwrap());run(&mut bank,g,1,|effect|owner.initialize_template(native,effect)).result.unwrap();}
 (bank,owner,native)
}
/// 🧪️ LAW: a partly initialized backing refuses a plan that promises something else (another part count or another quote for its next part) in EVERY profile; only the identity of the plan's function pointers is profile bound.
#[test]fn a_changed_native_plan_is_refused_in_every_profile(){
 let(mut bank,mut owner,native)=partly_seeded();let seeded=owner.seeded_bytes();
 let fewer=unsafe{NativeSeedTemplate::fields("test.template.interior-header",9,field_size,field_write::<true>)};let requoted=unsafe{NativeSeedTemplate::fields("test.template.interior-header",10,field_size_other,field_write::<true>)};
 assert!(owner.template_seed_demand(fewer).is_err());assert!(owner.template_seed_demand(requoted).is_err());
 assert_eq!(owner.seeded_bytes(),seeded);let g=grant(owner.release_demand());run(&mut bank,g,1,|effect|owner.release(effect)).result.unwrap();let _=native;
}
/// 🧪️ LAW: one native plan whose functions own several addresses (a small or generic function is instantiated once per codegen unit or crate) is still the plan the backing started with; a twin plan with the same identity, parts and quotes continues the seed in every profile.
#[test]fn an_equivalent_native_plan_continues_the_seed_in_every_profile(){
 let(mut bank,mut owner,native)=partly_seeded();let twin=unsafe{NativeSeedTemplate::fields("test.template.interior-header",10,field_size,field_write_twin)};
 {
  let before=owner.seeded_bytes();let g=grant(owner.template_seed_demand(twin).unwrap());run(&mut bank,g,1,|effect|owner.initialize_template(twin,effect)).result.unwrap();
  assert!(owner.seeded_bytes()>before&&!owner.initialized(),"the twin plan advanced the partial seed");let _=native;
 }
 let g=grant(owner.release_demand());run(&mut bank,g,1,|effect|owner.release(effect)).result.unwrap();
}

/// 🧪️ LAW: every native seed plan constructor in the framework names a stable identity literal that no other constructor site uses; test plans (`test.` prefix) may repeat one identity on purpose.
#[test]fn every_native_seed_plan_identity_is_unique(){
 fn walk(dir:&std::path::Path,seen:&mut std::collections::BTreeSet<String>){
  for entry in std::fs::read_dir(dir).unwrap().flatten(){let path=entry.path();let name=entry.file_name().to_string_lossy().into_owned();
   if path.is_dir(){if name!="target"&&name!="node_modules"&&!name.starts_with('.'){walk(&path,seen)}continue}
   if !name.ends_with(".rs")||path.ends_with("📦️storage/🧪️tests/template.rs"){continue}let Ok(text)=std::fs::read_to_string(&path)else{continue};
   for marker in["NativeSeedTemplate::fields(","NativeSeedTemplate::new("]{let mut rest=text.as_str();while let Some(at)=rest.find(marker){rest=&rest[at+marker.len()..];
    let head=rest.trim_start();let id=if let Some(quoted)=head.strip_prefix('"'){quoted.split('"').next().unwrap().to_string()}else if let Some(quoted)=head.strip_prefix("concat!(\""){format!("{}*",quoted.split('"').next().unwrap())}else if let Some(quoted)=head.strip_prefix("if subset{\""){quoted.split('"').next().unwrap().to_string()}else{continue};
    if id.starts_with("test."){continue}
    assert!(seen.insert(id.clone()),"native seed plan identity {id} is used twice (second use in {})",path.display());
   }}
  }
 }
 let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../../..");let mut seen=std::collections::BTreeSet::new();walk(&root,&mut seen);
 assert!(seen.len()>=15,"expected the framework seed plans, found {}",seen.len());
 for id in &seen{assert!(id.chars().all(|c|c.is_ascii_lowercase()||c=='.'||c=='-'||c=='*'),"identity {id} must be a lowercase dotted literal")}
}
