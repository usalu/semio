#!/usr/bin/env python3
"""Writes the retained grouped-vs-flat equality test of the stage from the live hand-written retained fixture: the single-leaf `Preparation`, its driver helpers and the issuer laws are copied with `Operation` generalised to a host row type, so the grouped host and the flat host run the very same leaf semantics."""
import os, re, subprocess
ROOT = "/Users/ueli/Documents/semio"
TICKET = os.path.join(ROOT, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY")
STAGE = "/Users/ueli/Documents/semio-stages/energy-grouped"
R = "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained"
source = open(os.path.join(ROOT, R, "🧪️tests/🦀️.rs")).read().split("\n")


def block(start, end):
    first = next(i for i, l in enumerate(source) if l.startswith(start))
    last = next(i for i in range(first, len(source)) if source[i].startswith(end))
    return "\n".join(source[first:last])


preparation = block("struct Preparation{", "fn grant(d:RetirementDemand)")
preparation = preparation.replace("impl RetainedMutation<Projection> for Operation{type Preparation=Preparation;}\n", "")
preparation = preparation.replace("struct Preparation{", "struct LeafPrep<M:Host>{owner:std::marker::PhantomData<fn()->M>,")
preparation = preparation.replace("impl RetainedMutationPreparation<Projection,Operation> for Preparation{", "impl<M:Host> RetainedMutationPreparation<Projection,M> for LeafPrep<M>{")
preparation = preparation.replace("impl Drop for Preparation{", "impl<M:Host> Drop for LeafPrep<M>{")
preparation = preparation.replace("fn new()->Self{Self{decision:", "fn new()->Self{Self{owner:std::marker::PhantomData,decision:")
preparation = preparation.replace("Vec<Operation>", "Vec<M>").replace("FactoryVectorRetirement<Operation>", "FactoryVectorRetirement<M>").replace("FactoryVectorRetirement::<Operation>", "FactoryVectorRetirement::<M>")
preparation = preparation.replace("RetainedCloneRef<'_,Operation>", "RetainedCloneRef<'_,M>").replace("RetainedMutationCloseContext<'_,Operation>", "RetainedMutationCloseContext<'_,M>").replace("size_of::<Operation>()", "size_of::<M>()")
preparation = preparation.replace("m.get().refused", "m.get().operation().refused").replace("m.get().set", "m.get().operation().set")
preparation = preparation.replace("push(Operation{set:p.get().value,refused:false})", "push(M::from(Operation{set:p.get().value,refused:false}))")
leftover = re.findall(r"[^:\w]Operation[^\w{]", preparation.replace("M::from(Operation{", ""))
assert not leftover, f"unconverted Operation type left in the generic preparation: {leftover[:3]}"

helpers = []
for name in ("fn owner_close_turn(", "fn close_owner(", "fn decision(", "fn inverse(", "fn birth("):
    line = next(l for l in source if l.startswith(name))
    line = line.replace("RetainedMutationOwner<Projection,Operation>", "RetainedMutationOwner<Projection,H>").replace("RetainedMutationCloseContext<'_,Operation>", "RetainedMutationCloseContext<'_,H>")
    line = line.replace("FixtureSource<Operation>", "FixtureSource<H>").replace("RetainedMutationInverseStep<Operation>", "RetainedMutationInverseStep<H>")
    line = line.replace("begin_retained_mutation::<Projection,Operation>", "begin_retained_mutation::<Projection,H>").replace("retained_mutation_birth_demand::<Projection,Operation>", "retained_mutation_birth_demand::<Projection,H>")
    line = re.sub(r"^fn (\w+)\(", r"fn \1_of<H:Host>(", line)
    line = line.replace("fn birth_of<H:Host>()->", "fn birth_of<H:Host>()->")
    helpers.append(line)
helpers = "\n".join(helpers)

header = '''//! 👥️ A family enum joined to a grouped root behaves as the flat host on every wire value, decision, inverse row and closure, and differs only where the physical row size does; the flat host is the independent oracle for behaviour and for the wire value.
use super::*;
use crate::RetainedGroupPreparation;
use semio_framework_value::{factory::RetireGroup,FromValue,ToValue};

trait Host:Clone+std::fmt::Debug+PartialEq+RetireOwned+Sync+Send+From<Operation>+Mutation<Projection,Diff=Diff>+RetainedMutation<Projection>+ToValue+FromValue+'static{fn operation(&self)->&Operation;}
macro_rules! host_mutation{($host:ty)=>{impl Mutation<Projection> for $host{type Diff=Diff;const DESCRIPTORS:&'static[MutationLeafDescriptor]=&[];fn descriptor(&self)->&'static MutationLeafDescriptor{panic!("retained fixture has no cold descriptor")}}};}

#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
#[value(rename_all="camelCase")]
struct Ballast{a:u64,b:u64,c:u64,d:u64}
#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
#[value(tag="mutation",rename_all="camelCase")]
enum Wide{Operation(Operation),Ballast(Ballast)}
#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
#[value(wire_variants,tag="mutation",rename_all="camelCase")]
enum Family{Operation(Operation)}
#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
#[value(wire_variants,tag="mutation",rename_all="camelCase")]
enum Extras{Ballast(Ballast)}
#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
#[value(grouped,tag="mutation")]
enum Grouped{Family(Family),Extras(Extras)}
host_mutation!(Wide);host_mutation!(Family);host_mutation!(Grouped);
impl From<Operation> for Wide{fn from(value:Operation)->Self{Self::Operation(value)}}
impl From<Operation> for Family{fn from(value:Operation)->Self{Self::Operation(value)}}
impl From<Family> for Grouped{fn from(value:Family)->Self{Self::Family(value)}}
impl From<Operation> for Grouped{fn from(value:Operation)->Self{Self::Family(value.into())}}
impl RetireGroup<Family> for Grouped{fn into_group(self)->Result<Family,Self>{match self{Self::Family(group)=>Ok(group),other=>Err(other)}}}
impl Host for Wide{fn operation(&self)->&Operation{match self{Self::Operation(value)=>value,Self::Ballast(_)=>panic!("ballast carries no operation")}}}
impl Host for Family{fn operation(&self)->&Operation{let Self::Operation(value)=self;value}}
impl Host for Grouped{fn operation(&self)->&Operation{match self{Self::Family(Family::Operation(value))=>value,Self::Extras(_)=>panic!("extras carry no operation")}}}
impl RetainedMutation<Projection> for Wide{type Preparation=LeafPrep<Wide>;}
impl RetainedMutation<Projection> for Family{type Preparation=LeafPrep<Family>;}
impl RetainedMutation<Projection> for Grouped{type Preparation=GroupedPrep;}

/// 🪆️ The root-level preparation the grouped derive emits for one retained family: it projects the family value and forwards every port to the adapter.
struct GroupedPrep{leaf:RetainedGroupPreparation<Projection,Grouped,Family>}
fn family<'a>(mutation:RetainedCloneRef<'a,Grouped>)->RetainedCloneRef<'a,Family>{mutation.project(0,|operation|match operation{Grouped::Family(group)=>group,_=>unreachable!("immutable retained family discriminator")})}
impl RetainedMutationPreparation<Projection,Grouped> for GroupedPrep{
 fn new()->Self{Self{leaf:<RetainedGroupPreparation<Projection,Grouped,Family> as RetainedMutationLeafPreparation<Projection,Grouped,Family>>::new()}}
 fn birth_work()->Result<u64,ValueError>{<RetainedGroupPreparation<Projection,Grouped,Family> as RetainedMutationLeafPreparation<Projection,Grouped,Family>>::birth_work()}
 fn decision_demand(&self,m:RetainedCloneRef<'_,Grouped>,p:RetainedCloneRef<'_,Projection>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{self.leaf.decision_demand(family(m),p,body,max)}
 fn decision_work_demand(&self,m:RetainedCloneRef<'_,Grouped>,p:RetainedCloneRef<'_,Projection>,body:usize,max:u64)->Result<u64,ValueError>{self.leaf.decision_work_demand(family(m),p,body,max)}
 fn decide_reply<'r>(&mut self,m:RetainedCloneRef<'_,Grouped>,p:RetainedCloneRef<'_,Projection>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.leaf.decide_reply(family(m),p,body,max,effect,reply,recover)}
 fn take_decision(&mut self)->RetainedMutationDecision<Diff>{self.leaf.take_decision()}
 fn inverse_demand(&self,m:RetainedCloneRef<'_,Grouped>,p:RetainedCloneRef<'_,Projection>,d:RetainedCloneRef<'_,Diff>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{self.leaf.inverse_demand(family(m),p,d,body,max)}
 fn inverse_work_demand(&self,m:RetainedCloneRef<'_,Grouped>,p:RetainedCloneRef<'_,Projection>,d:RetainedCloneRef<'_,Diff>,body:usize,max:u64)->Result<u64,ValueError>{self.leaf.inverse_work_demand(family(m),p,d,body,max)}
 fn inverse_reply<'r>(&mut self,m:RetainedCloneRef<'_,Grouped>,p:RetainedCloneRef<'_,Projection>,d:RetainedCloneRef<'_,Diff>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.leaf.inverse_reply(family(m),p,d,body,max,effect,reply,recover)}
 fn take_inverse(&mut self)->Vec<Grouped>{self.leaf.take_inverse()}
 fn begin_close(&mut self){self.leaf.begin_close()}
 fn close_started(&self)->bool{self.leaf.close_started()}
 fn begin_close_demand(&self)->RetirementDemand{self.leaf.begin_close_demand()}
 fn begin_close_work_demand(&self)->u64{self.leaf.begin_close_work_demand()}
 fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{self.leaf.begin_close_paid(effect)}
 fn close_demand(&self,c:RetainedMutationCloseContext<'_,Grouped>,body:usize)->Result<RetirementDemand,ValueError>{self.leaf.close_demand(c,body)}
 fn close_work_demand(&self,c:RetainedMutationCloseContext<'_,Grouped>,body:usize)->Result<u64,ValueError>{self.leaf.close_work_demand(c,body)}
 fn requires_original_birth(&self)->bool{self.leaf.requires_original_birth()}
 fn requires_original_control(&self)->bool{self.leaf.requires_original_control()}
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,g:RetainedCloneGrant)->OriginalRetirementPoll{self.leaf.close_original_birth_step(original,g)}
 fn close_reply<'r>(&mut self,c:RetainedMutationCloseContext<'_,Grouped>,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.leaf.close_reply(c,original,body,effect,reply,recover)}
 fn terminal_is_empty(&self)->bool{self.leaf.terminal_is_empty()}
}
'''

driver = '''
/// 🧾️ Everything one scenario observably produces; the physical row size is the only axis the grouped host may change.
#[derive(Debug,PartialEq)]
struct Trace{decision:Option<Diff>,rows:Vec<Operation>,paid:(usize,usize,usize),closed:bool,inverse_turns:usize,close_turns:usize}
fn trace<H:Host>(case:&serde_json::Value,cancel_after_decision:bool)->Trace{
 let base=case["base"].as_i64().unwrap();let mut m=source(H::from(Operation{set:case["set"].as_i64().unwrap(),refused:case["refused"].as_bool().unwrap()}));let mut p=source(Projection{value:base,untouched:vec![1;16]});let post=PostFixture::new(Projection{value:base,untouched:vec![2;16]});
 let mut o=birth_of::<H>();let factory:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<H>>=Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<H>::default());let c=RetainedMutationCloseContext{mutations:&factory};
 let decided=decision_of(&mut o,&m,&p);let mut rows=Vec::new();let mut paid=(0usize,0usize,0usize);let mut inverse_turns=0;
 if let(Some(diff),false)=(decided.clone(),cancel_after_decision){
  let mut d=source(diff);let(mut apply,_)=begin_retained_diff::<Projection,Diff>(grant(retained_diff_birth_demand::<Projection,Diff>()),&mut None).unwrap().unwrap();preflight(&mut apply,&d,&p,&post);let a=apply.inverse_admission(d.borrow(),p.borrow()).unwrap();
  loop{let g=grant(o.inverse_demand(m.borrow(),&a,4096,UNITS).unwrap());inverse_turns+=1;match inverse_of(&mut o,&m,&a,g){RetainedMutationInverseStep::Progress(progress)=>{paid.0+=progress.retained_capacity_bytes;paid.1+=progress.released_bytes;paid.2+=progress.copied_bytes},RetainedMutationInverseStep::Ready(progress,ready)=>{paid.0+=progress.retained_capacity_bytes;paid.1+=progress.released_bytes;paid.2+=progress.copied_bytes;rows=ready.iter().map(|row|row.operation().clone()).collect();let mut ready=source(ready);close_source(&mut ready);break}}}
  close_diff(&mut apply);close_source(&mut d);
 }
 let mut close_turns=0;o.begin_close();while !o.terminal_is_empty(){let g=grant(o.close_demand(c,4096).unwrap());owner_close_turn_of(&mut o,c,g).result.unwrap();close_turns+=1;assert!(close_turns<10000);}
 close_source(&mut p);close_source(&mut m);
 Trace{decision:decided,rows,paid,closed:o.terminal_is_empty(),inverse_turns,close_turns}
}

/// ✂️ Cancellation after the inverse rows are prepared and before the owner hands them over: the root rows held by the host retire through the exact root issuer and every custody closes.
fn cancelled_with_prepared_rows<H:Host>(case:&serde_json::Value)->(bool,usize){
 let base=case["base"].as_i64().unwrap();let mut m=source(H::from(Operation{set:case["set"].as_i64().unwrap(),refused:case["refused"].as_bool().unwrap()}));let mut p=source(Projection{value:base,untouched:vec![1;16]});let post=PostFixture::new(Projection{value:base,untouched:vec![2;16]});
 let mut o=birth_of::<H>();let factory:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<H>>=Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<H>::default());let c=RetainedMutationCloseContext{mutations:&factory};
 let Some(diff)=decision_of(&mut o,&m,&p)else{o.begin_close();while !o.terminal_is_empty(){let g=grant(o.close_demand(c,4096).unwrap());owner_close_turn_of(&mut o,c,g).result.unwrap();}close_source(&mut p);close_source(&mut m);return(true,0)};
 let mut d=source(diff);let(mut apply,_)=begin_retained_diff::<Projection,Diff>(grant(retained_diff_birth_demand::<Projection,Diff>()),&mut None).unwrap().unwrap();preflight(&mut apply,&d,&p,&post);let a=apply.inverse_admission(d.borrow(),p.borrow()).unwrap();
 let mut turns=0;while o.phase!=4{turns+=1;assert!(turns<1000);let g=grant(o.inverse_demand(m.borrow(),&a,4096,UNITS).unwrap());let _=inverse_of(&mut o,&m,&a,g);}
 let mut close_turns=0;o.begin_close();while !o.terminal_is_empty(){let g=grant(o.close_demand(c,4096).unwrap());owner_close_turn_of(&mut o,c,g).result.unwrap();close_turns+=1;assert!(close_turns<10000);}
 close_diff(&mut apply);close_source(&mut d);close_source(&mut p);close_source(&mut m);(o.terminal_is_empty(),close_turns)
}
'''

tests = '''
fn corpus()->serde_json::Value{serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()}

/// 🔁️ Grouped and flat hosts decide, invert and close identically; only the physical row buffer of the family differs, by exactly the size difference of the two row types.
#[test]
fn grouped_dispatch_matches_flat_dispatch_for_decision_inverse_rows_and_closure(){
 for case in corpus()["cases"].as_array().unwrap(){
  let flat=trace::<Wide>(case,false);let grouped=trace::<Grouped>(case,false);
  assert_eq!(flat.decision,grouped.decision,"{} decision",case["id"]);assert_eq!(flat.rows,grouped.rows,"{} inverse rows",case["id"]);
  assert!(flat.closed&&grouped.closed);assert_eq!(flat.close_turns,grouped.close_turns,"{} closure turns",case["id"]);assert_eq!(flat.inverse_turns,grouped.inverse_turns,"{} inverse turns",case["id"]);
  assert_eq!(size_of::<Wide>(),size_of::<Grouped>(),"both roots are equally wide");assert!(size_of::<Family>()<size_of::<Grouped>(),"the fixture family is narrower than its root");
  let rows=flat.rows.len();
  assert_eq!((flat.paid.0,flat.paid.1),(rows*size_of::<Wide>(),0),"{} flat paid totals",case["id"]);
  assert_eq!((grouped.paid.0,grouped.paid.1),(rows*(size_of::<Family>()+size_of::<Grouped>()),rows*size_of::<Family>()),"{} grouped paid totals: family buffer, root-row buffer and the released family buffer are all charged",case["id"]);
  assert!(grouped.paid.2>=flat.paid.2,"{} the grouped path copies at least the flat bytes",case["id"]);
 }
}

/// ✂️ Cancellation after the decision, before any inverse row exists, closes both hosts to the same terminal state in the same number of turns.
#[test]
fn grouped_cancellation_closes_like_flat_cancellation(){
 for case in corpus()["cases"].as_array().unwrap(){let flat=trace::<Wide>(case,true);let grouped=trace::<Grouped>(case,true);assert_eq!(flat.decision,grouped.decision);assert!(flat.rows.is_empty()&&grouped.rows.is_empty());assert!(flat.closed&&grouped.closed);assert_eq!(flat.close_turns,grouped.close_turns,"{} cancelled closure turns",case["id"]);}
}

/// ✂️ Prepared root rows held by the grouped host retire and close like the flat host rows.
#[test]
fn grouped_cancellation_with_prepared_rows_retires_root_rows(){
 for case in corpus()["cases"].as_array().unwrap(){let(flat_closed,_)=cancelled_with_prepared_rows::<Wide>(case);let(grouped_closed,_)=cancelled_with_prepared_rows::<Grouped>(case);assert!(flat_closed&&grouped_closed,"{} prepared-row cancellation closes both hosts",case["id"]);}
}

/// 📦️ The grouped root puts exactly the wire value of the flat enum on the wire and reads it back, in both directions.
#[test]
fn grouped_wire_value_equals_flat_wire_value(){
 for case in corpus()["cases"].as_array().unwrap(){
  let operation=Operation{set:case["set"].as_i64().unwrap(),refused:case["refused"].as_bool().unwrap()};
  let flat=Wide::Operation(operation.clone()).to_value();let grouped=Grouped::Family(Family::Operation(operation.clone())).to_value();
  assert_eq!(flat,grouped,"{} wire value",case["id"]);assert_eq!(flat.get("mutation").and_then(|tag|tag.as_str()),Some("operation"));
  assert_eq!(Grouped::from_value(flat.clone()).unwrap(),Grouped::Family(Family::Operation(operation.clone())));assert_eq!(Wide::from_value(grouped).unwrap(),Wide::Operation(operation));
 }
 let ballast=Ballast{a:1,b:2,c:3,d:4};assert_eq!(Wide::Ballast(ballast.clone()).to_value(),Grouped::Extras(Extras::Ballast(ballast)).to_value());
}

/// 🏭️ A family row quotes retirement exactly as the root quotes the wrapped row, so inverse custody is paid in root terms.
#[test]
fn family_rows_quote_in_root_terms(){
 use semio_framework_value::ArtifactOwnedValueRetirementFactory as Factory;
 for case in corpus()["cases"].as_array().unwrap(){
  let row=Operation{set:case["set"].as_i64().unwrap(),refused:case["refused"].as_bool().unwrap()};let family=Family::Operation(row.clone());let wrapped=Grouped::Family(family.clone());
  let view=semio_framework_value::factory::group_retirement_view::<Grouped,Family>();let root=semio_framework_value::factory::OwnedValueRetirementFactory::<Grouped>::default();
  assert_eq!(view.retirement_birth_bytes(&family),root.retirement_birth_bytes(&wrapped));assert_eq!(view.retire_owned_demands(&family).unwrap(),root.retire_owned_demands(&wrapped).unwrap());assert_eq!(view.retire_owned_work_demand(&family).unwrap(),root.retire_owned_work_demand(&wrapped).unwrap());
 }
}
'''

os.makedirs(os.path.join(STAGE, "tree", R, "🧪️tests/👥️grouped/🧫️fixtures"), exist_ok=True)
env = dict(os.environ, SEMIO_MACHINE_STATE_DIRECTORY=f"{ROOT}/.cache", SEMIO_LANGUAGE="en")
staged_tests = os.path.join(STAGE, "tree", R, "🧪️tests/🦀️.rs")
if not os.path.exists(staged_tests):
    subprocess.run(["repo", "land", "checkout", STAGE, f"{R}/🧪️tests/🦀️.rs"], cwd=TICKET, env=env, check=True, capture_output=True)
text = open(staged_tests).read()
mount = '\n#[path="👥️grouped/🦀️.rs"]\nmod grouped;\n'
if mount not in text:
    open(staged_tests, "w").write(text.rstrip("\n") + "\n" + mount)
open(os.path.join(STAGE, "tree", R, "🧪️tests/👥️grouped/🦀️.rs"), "w").write(header + "\n" + preparation + "\n" + helpers + "\n" + driver + tests)
print("fixture written")
