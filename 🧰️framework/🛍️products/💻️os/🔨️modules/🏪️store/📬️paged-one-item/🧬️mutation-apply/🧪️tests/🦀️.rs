//! 🧪️ The generic `Mutation<S>` structural edit prepares insert, remove, replace and multi-row removal over documents of any size, restores the base through its ordered inverse rows and conserves custody through every cancellation frontier.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
#[path="../../../../../../../🔨️modules/🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs"]
mod post_fixture;
use post_fixture::PostFixture;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetirementDemand};
#[path="../../🧪️tests/⏱️effect/🦀️.rs"]
mod effect;
use semio_os_spr::{ColdMutation,ColdMutationDiff,ColdDiffAlgebra};
use semio_os_store_one_item_batch::paged_one_item as paged;
use semio_os_spr as protocol;
use paged::mutation_apply_preparation_factory;
use paged::PagedOneItemEdit;

use semio_os_spr::{ApplyCapability, DiffAlgebra, MutationApplyError, MutationApplyResult, MutationComposition, MutationDiff, MutationDiffParticipation, MutationInvertibility, MutationLanguageSurface, MutationLeafDescriptor, MutationOutcome, MutationOutcomeClass, OpBinary};
use semio_os_store_one_item::{ArtifactStoreOneItemGrant, ArtifactStoreOneItemPreparationStep};
use semio_os_store_one_item_publication::{ArtifactStoreOneItemLiveAuthority, ArtifactStoreOneItemPreparation, ArtifactStoreOneItemPreparationFactory, ArtifactStoreOneItemPreparationRequest};
use semio_os_store_command::HistoryLane;
use semio_framework_value_snapshot_read::{SnapshotRead, SnapshotReadRegistryHandle};
use semio_os_spr::{Mutation};
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
use semio_framework_value::{OwnedValueRetirementFactory, SharedValueRetirementFactory};
use semio_framework_value::{FromValue, ToValue, ValueError, ValueRefusalKind};
use serde_json::{json, Value};
fn close_into_step(owner:&mut dyn semio_framework_value::ErasedSnapshotRetirement,body:usize,quoted:semio_framework_value::retained_clone::RetainedCloneGrant)->semio_framework_value::retained_clone::RetainedCloneProgress{
    use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect};
    use semio_framework_value::retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,RetainedCloneStep};
    let answer=semio_framework_value_clone_source_testing::drive::drive_reply(quoted,1<<20,|answer:&Result<RetainedCloneStep,OriginalRetirementFailure>|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'_,RetainedCloneStep,OriginalRetirementFailure>,recover|->Result<OriginalEffectReplyComplete<'_,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{if recover{owner.recover_close_into(body,effect,reply)}else{owner.close_into(body,effect,reply)}});
    answer.result.unwrap_or_else(|_|panic!("prepared original close refused")).progress()
}
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

thread_local! {
    static ORIGINAL_ISSUER_RETIRES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static APPLY_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static INVERSE_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static DIFF_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static DIFF_RETIRES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[path="🌳️immutable-root/🦀️.rs"]
mod immutable_root;
use immutable_root::*;
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase", deny_unknown_fields)]
enum Op { Insert { index: usize, id: String, text: String }, Remove { index: usize }, SetText { index: usize, text: String } }

#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
struct Diff { ops: Vec<Op> }

fn refusal(message: &str) -> MutationApplyError { MutationApplyError { code: "mutation.apply.missing-target".into(), message: message.into(), target: Vec::new() } }

impl<D> MutationDiff<D> for Diff {
    fn retire_cold(self) { DIFF_RETIRES.set(DIFF_RETIRES.get() + 1); }
}
impl ColdMutationDiff<PlainDocument> for Diff {
    fn absorb(&mut self,other:Self){self.ops.extend(other.ops);}

    fn apply(&self,next:&mut PlainDocument,_capability:ApplyCapability)->MutationApplyResult<()>{
        APPLY_CALLS.set(APPLY_CALLS.get()+1);
        let mut value=next.plain();
        let mut length=value.nodes.len();
        for op in &self.ops{
            match op{Op::Insert{index,..}if *index<=length=>length+=1,Op::Remove{index}if *index<length=>length-=1,Op::SetText{index,..}if *index<length=>{},_=>return Err(refusal("node index out of range"))}
        }
        for op in &self.ops{
            match op{Op::Insert{index,id,text}=>value.nodes.insert(*index,PlainNode{id:id.clone(),text:text.clone()}),Op::Remove{index}=>{value.nodes.remove(*index);},Op::SetText{index,text}=>value.nodes[*index].text=text.clone()}
        }
        next.replace_plain(value);Ok(())
    }
}
impl<D> DiffAlgebra<D> for Diff{
    fn is_empty(&self)->bool{self.ops.is_empty()}
}
impl ColdDiffAlgebra<PlainDocument> for Diff{
    fn inverse(&self,base:&PlainDocument)->Self{
        let mut nodes=base.plain().nodes;let mut inverse=Vec::new();
        for op in &self.ops{
            match op{Op::Insert{index,id,text}=>{nodes.insert(*index,PlainNode{id:id.clone(),text:text.clone()});inverse.push(Op::Remove{index:*index});},Op::Remove{index}=>{let node=nodes.remove(*index);inverse.push(Op::Insert{index:*index,id:node.id,text:node.text});},Op::SetText{index,text}=>inverse.push(Op::SetText{index:*index,text:std::mem::replace(&mut nodes[*index].text,text.clone())})}
        }
        inverse.reverse();Self{ops:inverse}
    }
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase", deny_unknown_fields)]
#[value(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase", deny_unknown_fields)]
enum DocumentMutation { Insert { index: usize, id: String, text: String }, Remove { index: usize }, SetText { index: usize, text: String }, RemoveRange { start: usize, count: usize }, Diagnostic { level: String, code: String, message: String } }

const fn descriptor(kind: &'static str, variant: &'static str) -> MutationLeafDescriptor {
    MutationLeafDescriptor {
        schema_version: 1,
        owner: "store/paged-one-item/mutation-apply",
        semantic_kind: kind,
        display_name: kind,
        emoji: "🧬️",
        aggregate_variant: variant,
        payload_schema: "test.document",
        text_opcode: None,
        binary_tag: None,
        invertibility: MutationInvertibility::ExplicitMutation,
        diff_participation: MutationDiffParticipation::Detect,
        outcome_classes: &[MutationOutcomeClass::Applied],
        composition: MutationComposition::Atomic,
        required_language_surfaces: &[MutationLanguageSurface::Rust],
    }
}

fn out_of_range() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "node index out of range") }

impl<D> Mutation<D> for DocumentMutation {
    type Diff = Diff;
    const DESCRIPTORS: &'static [MutationLeafDescriptor] = &[descriptor("insert", "Insert"), descriptor("remove", "Remove"), descriptor("set-text", "SetText"), descriptor("remove-range", "RemoveRange"), descriptor("diagnostic", "Diagnostic")];
    fn descriptor(&self) -> &'static MutationLeafDescriptor {
        &<Self as Mutation<D>>::DESCRIPTORS[match self { Self::Insert { .. } => 0, Self::Remove { .. } => 1, Self::SetText { .. } => 2, Self::RemoveRange { .. } => 3, Self::Diagnostic { .. } => 4 }]
    }
    fn inverse_rows(&self) -> usize { match self { Self::RemoveRange { count, .. } => (*count).max(1), _ => 1 } }
}
impl ColdMutation<PlainDocument> for DocumentMutation {
    type ReferenceDiff = Diff;
    fn diff(&self, _base: &PlainDocument) -> MutationOutcome<Diff> {
        DIFF_CALLS.set(DIFF_CALLS.get() + 1);
        let outcome = MutationOutcome::new(Diff {
            ops: match self {
                Self::Insert { index, id, text } => vec![Op::Insert { index: *index, id: id.clone(), text: text.clone() }],
                Self::Remove { index } => vec![Op::Remove { index: *index }],
                Self::SetText { index, text } => vec![Op::SetText { index: *index, text: text.clone() }],
                Self::RemoveRange { start, count } => (0..*count).map(|_| Op::Remove { index: *start }).collect(),
                Self::Diagnostic { .. } => vec![Op::SetText { index: 0, text: "diagnostic applied".into() }],
            },
        });
        match self {
            Self::Diagnostic { level, code, message } => {
                let row = match level.as_str() {
                    "info" => protocol::MutationMessage::info(code.clone(), message.clone()),
                    "warning" => protocol::MutationMessage::warning(code.clone(), message.clone()),
                    "error" => protocol::MutationMessage::error(code.clone(), message.clone()),
                    "fatal" => protocol::MutationMessage::fatal(code.clone(), message.clone()),
                    _ => unreachable!(),
                };
                outcome.absorb_messages([row.at(["a"])])
            }
            _ => outcome,
        }
    }
    fn inverse(&self, base: &PlainDocument) -> Result<Vec<Self>, ValueError> {
        INVERSE_CALLS.set(INVERSE_CALLS.get() + 1);
        let node = |index: usize| base.node_parts(index).ok_or_else(out_of_range);
        Ok(match self {
            Self::Diagnostic { .. } => vec![Self::SetText { index: 0, text: node(0)?.1.clone() }],
            Self::Insert { index, .. } if *index <= base.node_len() => vec![Self::Remove { index: *index }],
            Self::Insert { .. } => return Err(out_of_range()),
            Self::Remove { index } => { let node = node(*index)?; vec![Self::Insert { index: *index, id: node.0.clone(), text: node.1.clone() }] }
            Self::SetText { index, .. } => vec![Self::SetText { index: *index, text: node(*index)?.1.clone() }],
            Self::RemoveRange { start, count } => (0..*count).map(|offset| node(start + offset).map(|node| Self::Insert { index: start + offset, id: node.0.clone(), text: node.1.clone() })).collect::<Result<_, _>>()?,
        })
    }
}

impl OpBinary for DocumentMutation {
    fn encode_op(&self) -> Result<Vec<u8>, semio_os_spr::ProtocolError> { serde_json::to_vec(self).map_err(|error| semio_os_spr::ProtocolError::Io(error.to_string())) }
    fn decode_op(bytes: &[u8]) -> Result<Self, semio_os_spr::ProtocolError> { serde_json::from_slice(bytes).map_err(|error| semio_os_spr::ProtocolError::Io(error.to_string())) }
}

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }
fn document(json: &Value) -> Document { serde_json::from_value(json.clone()).unwrap() }
fn mutation(json: &Value) -> DocumentMutation { serde_json::from_value(json.clone()).unwrap() }
fn rows(json: &Value) -> Vec<DocumentMutation> { json.as_array().unwrap().iter().map(mutation).collect() }
fn pairs(document:&impl FixtureDocument)->Value{Value::Array((0..document.node_len()).map(|index|{let(id,text)=document.node_parts(index).unwrap();json!([id,text])}).collect())}

fn grant(copy: usize, capacity: usize) -> ArtifactStoreOneItemGrant {
    ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: capacity, maximum_release_bytes: 1 << 26, maximum_depth: 4096 }
}
const WIDE: usize = 1 << 26;

struct OriginalSource<T: semio_framework_value::retirement::RetireOwned + Sync>(semio_framework_value::retained_clone::RetainedCloneSource<T>);

impl<T: semio_framework_value::retirement::RetireOwned + Sync> OriginalSource<T> {
    fn new(original: T) -> Self {
        Self(semio_framework_value::testing::admit_owned_source(original, ()).0)
    }
    fn borrow(&self) -> semio_framework_value::retained_clone::RetainedCloneRef<'_, T> { self.0.try_borrow().unwrap() }
}

impl<T: semio_framework_value::retirement::RetireOwned + Sync> OriginalSource<T> {
    fn close(&mut self) {
        if std::thread::panicking() { return; }
        for _ in 0..100000 {
            if self.0.terminal_is_empty() { return; }
            let demand = self.0.next_close_demand(4096).unwrap();
            let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            assert!(effect::settled(effect::with_effect(grant,effect::CPU,|effect|self.0.close_step(grant.maximum_copy_bytes,effect)).0).result.unwrap().progress().fits(grant));
        }
        panic!("original test source did not physically close");
    }
}

impl<T:semio_framework_value::retirement::RetireOwned+Sync> Drop for OriginalSource<T>{
    fn drop(&mut self){assert!(std::thread::panicking()||self.0.terminal_is_empty(),"test original source requires explicit granted close");}
}
struct Stall;

enum Outcome { Completed { post: PlainDocument, inverse: Vec<DocumentMutation>, turns: usize, retained: usize, peak: usize, messages: Vec<protocol::MutationMessage> }, Cancelled, Refused(ValueError) }

#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct OriginalMutationIssuer;
impl semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation> for OriginalMutationIssuer {fn retire_owned_work_demand(&self,_:&DocumentMutation)->Result<u64,semio_framework_value::ValueError>{Ok(1)}
    fn retirement_birth_bytes(&self, value: &DocumentMutation) -> usize { semio_framework_value::ArtifactOwnedValueRetirementFactory::retirement_birth_bytes(&OwnedValueRetirementFactory::<DocumentMutation>::default(), value) }

    fn retire_owned_demands(&self,value:&DocumentMutation)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{semio_framework_value::ArtifactOwnedValueRetirementFactory::<DocumentMutation>::retire_owned_demands(&OwnedValueRetirementFactory::<DocumentMutation>::default(),value)}
    fn retire_owned<'reply>(&self,value:&mut Option<DocumentMutation>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::factory::FactoryProducerReply<'reply,dyn semio_framework_value::ErasedSnapshotRetirement,semio_framework_value::OriginalRetirementFailure>)->semio_framework_value::factory::FactoryProducerReplyComplete<'reply,semio_framework_value::OriginalRetirementFailure>{ORIGINAL_ISSUER_RETIRES.set(ORIGINAL_ISSUER_RETIRES.get() + 1);semio_framework_value::ArtifactOwnedValueRetirementFactory::<DocumentMutation>::retire_owned(&OwnedValueRetirementFactory::<DocumentMutation>::default(),value,effect,reply)}
    fn recover_retire_owned<'reply>(&self,value:&mut Option<DocumentMutation>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::factory::FactoryProducerReply<'reply,dyn semio_framework_value::ErasedSnapshotRetirement,semio_framework_value::OriginalRetirementFailure>)->semio_framework_value::factory::FactoryProducerReplyComplete<'reply,semio_framework_value::OriginalRetirementFailure>{semio_framework_value::ArtifactOwnedValueRetirementFactory::<DocumentMutation>::recover_retire_owned(&OwnedValueRetirementFactory::<DocumentMutation>::default(),value,effect,reply)}
}

const RECEIVER_TURNS:usize=1_100_032;
const RECEIVER_WORK:u64=1<<20;
/// 🔥️ Bounds the fixture's original decoder admission across resumable receiving turns.
const RECEIVER_OPEN_TURNS:usize=1024;
fn receiver_clock()->Option<u64>{Some(1)}
fn receiver_source(original:semio_framework_value::retained_clone::RetainedCloneGrant)->semio_framework_value::retained_clone::RetainedCloneGrant{
    let extent=|bytes:usize|bytes.max(WIDE).checked_mul(RECEIVER_TURNS).expect("finite fixture source extent");
    semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:original.maximum_items.max(1).checked_mul(RECEIVER_TURNS).unwrap(),maximum_copy_bytes:extent(original.maximum_copy_bytes),maximum_capacity_bytes:extent(original.maximum_capacity_bytes),maximum_release_bytes:extent(original.maximum_release_bytes),maximum_depth:original.maximum_depth.saturating_add(32).max(4096)}
}
trait ReceiverReceipt{fn receipt(&self)->semio_framework_value::retained_clone::RetainedCloneProgress;}
impl ReceiverReceipt for ArtifactStoreOneItemPreparationStep{fn receipt(&self)->semio_framework_value::retained_clone::RetainedCloneProgress{self.ownership_progress()}}
impl ReceiverReceipt for semio_framework_value::retained_clone::RetainedCloneStep{fn receipt(&self)->semio_framework_value::retained_clone::RetainedCloneProgress{self.progress()}}
impl ReceiverReceipt for semio_os_store_replay_operation::ArtifactReplayPreparationStep{fn receipt(&self)->semio_framework_value::retained_clone::RetainedCloneProgress{self.progress()}}
impl ReceiverReceipt for paged::PagedOneItemEditStep<DocumentMutation>{fn receipt(&self)->semio_framework_value::retained_clone::RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p,_)|Self::CompleteRows(p,_)|Self::CompleteOutcome(p,_,_)|Self::RefusedOutcome(p,_)=>*p}}}
impl<T:ReceiverReceipt> ReceiverReceipt for Result<T,ValueError>{fn receipt(&self)->semio_framework_value::retained_clone::RetainedCloneProgress{self.as_ref().map_or_else(ValueError::retained_progress,ReceiverReceipt::receipt)}}
impl<T:ReceiverReceipt> ReceiverReceipt for Result<T,semio_framework_value::OriginalReceivingPrimary>{fn receipt(&self)->semio_framework_value::retained_clone::RetainedCloneProgress{self.as_ref().map_or_else(semio_framework_value::OriginalReceivingPrimary::retained_progress,ReceiverReceipt::receipt)}}
impl<T:ReceiverReceipt> ReceiverReceipt for Result<T,semio_framework_value::OriginalRetirementFailure>{fn receipt(&self)->semio_framework_value::retained_clone::RetainedCloneProgress{self.as_ref().map_or_else(|failure|failure.retained_progress(),ReceiverReceipt::receipt)}}
impl<T:ReceiverReceipt,U> ReceiverReceipt for (T,U){fn receipt(&self)->semio_framework_value::retained_clone::RetainedCloneProgress{self.0.receipt()}}
struct Received<T>{value:T,progress:semio_framework_value::retained_clone::RetainedCloneProgress}
impl<T> ReceiverReceipt for Received<T>{fn receipt(&self)->semio_framework_value::retained_clone::RetainedCloneProgress{self.progress}}
struct Receiver { owner: semio_framework_job::OriginalJobDecodeOwner, caller:semio_framework_job::OriginalJobFixtureCaller }
impl Receiver {
    fn new(original: semio_framework_value::retained_clone::RetainedCloneGrant) -> Self {
        let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(1),semio_framework_job::Generation(1),receiver_source(original),receiver_clock,u64::MAX,RECEIVER_TURNS as u64*16);
        caller.retain_dispatch().expect("fixture retains its original Source dispatch");
        let mut owner=semio_framework_job::OriginalJobDecodeOwner::empty();let stock=caller.stock();
        for _ in 0..RECEIVER_OPEN_TURNS { if caller.turn(stock,|cx|Ok(owner.admit_step(cx)?)).unwrap(){break} }
        assert!(owner.source_loan_admitted(),"original decoder admission must finish");
        let mut receiver=Self { owner,caller };
        let demand=semio_framework_value::original_failure_storage_birth_demand();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth.max(1)};
        receiver.run(grant,|control|{let poll=control.with_retirement(grant,|same|{let funding:&mut dyn semio_framework_value::OriginalRetirementControl=same;Ok::<_,ValueError>(semio_framework_value::refill_original_failure_storage(funding,grant))})?;Ok::<_,ValueError>(effect::settled(poll).result.map_err(|failure|failure.primary().cloned().unwrap_or_else(||ValueError::invariant("fixture failure storage refused")))?)}).expect("original decoder failure storage admitted");
        receiver
    }
    fn run<T:ReceiverReceipt,E:Into<semio_framework_value::OriginalReceivingPrimary>>(&mut self, grant: semio_framework_value::retained_clone::RetainedCloneGrant, operation: impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<T, E>) -> Result<T, ValueError> {
        use semio_framework_job::{OriginalTurnFailure,OriginalTurnPrimary};
        let mut operation=Some(operation);
        let scope=semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: grant.maximum_items.saturating_add(32), maximum_copy_bytes: grant.maximum_copy_bytes.saturating_add(1<<20), maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_add(1<<20), maximum_release_bytes: grant.maximum_release_bytes.saturating_add(1<<20), maximum_depth: grant.maximum_depth.saturating_add(32) };
        for _ in 0..RECEIVER_OPEN_TURNS{
            let step=self.caller.turn_with_decoder(scope,&mut self.owner,|cx|{
                let mut out=None;let mut produced=None;
                let opened=cx.with_native_receiving_quoted(&mut out,(grant,RECEIVER_WORK),|control,_|{produced=Some(operation.take().expect("receiving operation runs once")(control));Ok(())})?;
                if !opened { assert!(produced.is_none(), "a denied receiving scope cannot invoke its operation"); return Ok(None); }
                let source=out.expect("opened native receiving returns its source outcome");
                if source.source_refusal.is_some() || source.call.is_err(){return Err(OriginalTurnFailure{effects:Default::default(),primary:OriginalTurnPrimary::NativeSource(source),receipt_refusal:None,context_refusal:None,work_refusal:None})}
                match produced.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original fixture receiving produced nothing"))?{
                    Ok(value)=>{cx.consume_receiving_retained(grant,value.receipt())?;Ok(Some(value))}
                    Err(failure)=>{let failure:semio_framework_value::OriginalReceivingPrimary=failure.into();let progress=failure.retained_progress();cx.consume_receiving_retained(grant,progress)?;Err(OriginalTurnFailure{effects:progress,primary:OriginalTurnPrimary::Receiving(failure),receipt_refusal:None,context_refusal:None,work_refusal:None})}
                }
            }).map_err(|failure|{
                assert!(failure.receipt_refusal.is_none()&&failure.context_refusal.is_none(),"original fixture failure must retain coherent receipts: {failure:?}");
                match failure.primary{
                    OriginalTurnPrimary::Receiving(primary)=>receiving_value(primary),
                    OriginalTurnPrimary::Value(error)=>error.with_retained_progress(failure.effects),
                    other=>panic!("fixture returns its original value refusal: {other:?}"),
                }
            })?;
            if let Some(value)=step{return Ok(value)}
        }
        panic!("original receiving scope did not open within its bounded fixture turns")
    }
    fn recover(&mut self, grant:RetainedCloneGrant, demand:RetirementDemand, run:impl FnOnce(&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>)->Result<RetainedCloneStep,ValueError>{
        let scope=RetainedCloneGrant{maximum_items:grant.maximum_items.max(256),maximum_copy_bytes:grant.maximum_copy_bytes.max(16<<20),maximum_capacity_bytes:grant.maximum_capacity_bytes.max(1<<20),maximum_release_bytes:grant.maximum_release_bytes.max(1<<20),maximum_depth:grant.maximum_depth.max(128)};
        let mut run=Some(run);let mut output=None;
        for _ in 0..RECEIVER_OPEN_TURNS {
            self.caller.retirement_turn_with_decoder(scope,&mut self.owner,|cx|{cx.recover_native_receiving(demand,|control|{let turn=run.take().expect("original native recovery runs once")(control);let result=turn.result.map_err(|failure|panic!("original native recovery failed under {demand:?}: {failure:?}"));output=result.as_ref().ok().copied();semio_framework_value::RetainedWorkOutcome{result,work:turn.work}})})
                .map_err(|failure|failure.primary_value().expect("fixture returns original recovery refusal").clone())?;
            if let Some(progress)=output{return Ok(RetainedCloneStep::Progress(progress))}
        }
        Err(ValueError::new(ValueRefusalKind::WorkLimit,format!("original native retirement scope did not open: demand {demand:?}, scope {scope:?}, remaining fuel {}, stock {:?}",self.caller.fuel_remaining(),self.caller.remaining_grant())))
    }
    fn retire(&mut self, grant: semio_framework_value::retained_clone::RetainedCloneGrant, run: impl for<'a,'b,'c,'d,'e> FnOnce(&'a mut semio_framework_value::RetainedAllocationEffect<'b>, &'c mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'d,'e>) -> semio_framework_value::OriginalRetirementPoll) -> Result<semio_framework_value::retained_clone::RetainedCloneStep, ValueError> {
        let mut output = None;
        self.caller.turn_with_decoder(grant,&mut self.owner,|cx|cx.with_original_work_loan(effect::CPU,u64::MAX,|cx|cx.with_original_retirement(|cx|{
            let turn = cx.with_original_effect(grant,|cx,effect|cx.with_native_retirement(|control|Ok::<_,ValueError>(run(effect,control))))?;
            if let Some((inner,_)) = turn { let turn = effect::settled(inner?); cx.consume_retained(turn.result.as_ref().map_or_else(|failure|failure.retained_progress(),|step|step.progress()))?; output = Some(turn.result); }
            Ok(())
        }))).map_err(|failure| failure.primary_value().expect("fixture returns its original value refusal").clone())?;
        match output { Some(Ok(step)) => Ok(step), Some(Err(failure)) => Err(failure.primary().or(failure.work_refusal()).or(failure.receipt_refusal()).cloned().unwrap_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated,"original retirement failed without a value cause"))), None => Ok(semio_framework_value::retained_clone::RetainedCloneStep::Progress(Default::default())) }
    }
    fn born<T>(&mut self,grant:semio_framework_value::retained_clone::RetainedCloneGrant,operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<(T,semio_framework_value::retained_clone::RetainedCloneProgress),ValueError>)->Result<T,ValueError>{self.run(grant,|control|operation(control).map(|(value,progress)|Received{value,progress})).map(|result|result.value)}
    fn finish(mut self) {
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:0,maximum_release_bytes:semio_framework_value::original_failure_storage_birth_demand().capacity_bytes,maximum_depth:1};
        let mut released=false;
        for _ in 0..RECEIVER_OPEN_TURNS {
            let step=self.retire(grant,|effect,control|{let outcome=semio_framework_value::OriginalRetirementControl::failure_storage_pool(control).release_step(effect.grant(),effect.maximum_work_units());effect.performed(u64::try_from(outcome.work).unwrap()).unwrap();semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:outcome.result.map_err(Into::into),work:effect.performed_work()})}).unwrap();
            if matches!(step,RetainedCloneStep::Complete(_)){released=true;break}
        }
        assert!(released,"original failure storage must be released");
        for _ in 0..100_000 {
            if self.owner.terminal_is_empty() {let stock=self.caller.stock();self.caller.retire(stock);return;}
            let demand = self.owner.retirement_demands(WIDE).unwrap();
            let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: demand.copy_bytes.max(16<<20), maximum_capacity_bytes: demand.capacity_bytes.max(1<<20), maximum_release_bytes: demand.release_bytes.max(1<<20), maximum_depth: demand.depth.max(128) };
            self.caller.turn(grant,|cx|{self.owner.close_on_source(cx)?;Ok(())}).unwrap();
        }
        panic!("original receiving owner did not close");
    }
}

fn receiving_value(primary: semio_framework_value::OriginalReceivingPrimary) -> ValueError {
    let progress = primary.retained_progress();
    let message = primary.message().to_owned();
    primary.primary.or(primary.quote_refusal).or(primary.allocation_refusal).or(primary.work_refusal).or(primary.work_overrun).or(primary.receipt_refusal).unwrap_or_else(|| ValueError::new(ValueRefusalKind::InvariantViolated, message)).with_retained_progress(progress)
}

const EDIT_BODY: usize = 4096;

fn step_edit(receiver: &mut Receiver, owner: &mut paged::MutationApplyEdit<Document, DocumentMutation>, before: &OriginalSource<Document>, mutation: &OriginalSource<DocumentMutation>, post: &mut PostFixture<Document>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<paged::PagedOneItemEditStep<DocumentMutation>, ValueError> {
    let mode = PagedOneItemEdit::post_mode(owner);
    if let Some(progress) = post.prepare_turn(mode, EDIT_BODY, grant)? { return Ok(paged::PagedOneItemEditStep::Progress(progress)); }
    receiver.run(grant, |control| owner.advance(before.borrow(), mutation.borrow(), post.access(mode)?, EDIT_BODY, grant, control))
}

fn prepare(build: &dyn Fn() -> (Document, DocumentMutation), grant: ArtifactStoreOneItemGrant, cancel_at: Option<usize>) -> Outcome {
    prepare_with(&mutation_apply_preparation_factory::<Document, DocumentMutation>(), build, grant, cancel_at)
}

fn prepare_with(factory: &Arc<dyn ArtifactStoreOneItemPreparationFactory<Document, DocumentMutation>>, build: &dyn Fn() -> (Document, DocumentMutation), grant: ArtifactStoreOneItemGrant, cancel_at: Option<usize>) -> Outcome {
    prepare_until(factory, build, grant, |turn, _| cancel_at == Some(turn))
}

fn prepare_until(
    factory: &Arc<dyn ArtifactStoreOneItemPreparationFactory<Document, DocumentMutation>>,
    build: &dyn Fn() -> (Document, DocumentMutation),
    grant: ArtifactStoreOneItemGrant,
    cancel: impl Fn(usize, &dyn ArtifactStoreOneItemPreparation<Document, DocumentMutation>) -> bool,
) -> Outcome {
    let ((document, mutation), _) = observe(build);
    let registry = SnapshotReadRegistryHandle::new();
    let root = Arc::new(document);
    let lease = registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_| panic!("registry admission"));
    let authority = Arc::new(ArtifactStoreOneItemLiveAuthority::mint(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), [0; 32], 0, 1, semio_os_spr::HybridLogicalTimestamp::new(1, 0), "actor".into(), None, None, None));
    let mutation_retirement: Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>> = Arc::new(OriginalMutationIssuer);
    let snapshot_retirement: Arc<dyn semio_framework_value::SnapshotRetirementFactory<Document>> = Arc::new(SharedValueRetirementFactory::<Document>::default());
    let request = ArtifactStoreOneItemPreparationRequest { operation: semio_framework_job::OperationId(1), generation: semio_framework_job::Generation(1), base_revision: [0; 32], lane: HistoryLane::Document, authority, base: SnapshotRead::new(Arc::clone(&root), lease), mutation, mutation_retirement: Arc::clone(&mutation_retirement), snapshot_retirement: Arc::clone(&snapshot_retirement) };
    let footprint = factory.preflight(&request.mutation, request.lane);
    let begun = factory.begin(request, grant);
    let mut owner = match begun {
        Ok((owner, receipt)) => { assert!(receipt.fits(grant.retained_grant())); owner }
        Err((error, request)) => { let ArtifactStoreOneItemPreparationRequest{base,mutation,authority,..}=request;drain_fixture(base);drain_fixture(mutation);drain_root(authority);drain_registry(registry, &root); drain_root(root);return if footprint.is_err() { Outcome::Refused(error) } else { eprintln!("fixture preparation begin refused: {error:?}"); std::panic::panic_any(Stall) }; }
    };
    let mut receiver = Receiver::new(grant.retained_grant());
    let mut prepared = None;
    let (mut idle, mut turns, mut refused, mut retained) = (0, 0, None, 0usize);
    let (mut live, mut peak) = (0usize, 0usize);
    for turn in 0..1_000_000 {
        if retained_semantics::ORIGINAL_CLOSE.get() && !retained_semantics::STALL_ORIGINAL_CLOSE.get() && retained_semantics::ORIGINAL_CLOSE_RECOVERS.get() == 0 {
            assert!(owner.has_pending_receiving_recovery(), "successful edit must expose its pending original plan close");
            assert!(owner.pending_receiving_recovery().is_some(), "recovery must loan the actual retained frame");
            let demand=owner.pending_receiving_demand().expect("original plan close keeps its quote");
            receiver.recover(grant.retained_grant(), demand, |control| owner.finish_receiving_recovery(grant.maximum_copy_bytes, control)).unwrap();
            continue;
        }
        if cancel(turn, &*owner) { owner.cancel(); break; }
        match receiver.run(grant.retained_grant(), |control| owner.advance(grant.maximum_copy_bytes, grant, control)) {
            Ok(ArtifactStoreOneItemPreparationStep::Prepared(_, progress)) => { assert!(progress.fits(grant.retained_grant())); retained += progress.retained_capacity_bytes; live += progress.retained_capacity_bytes; peak = peak.max(live); turns = turn + 1; assert_eq!(owner.prepared().unwrap().outcome_messages(), owner.outcome_messages(), "borrowed ready candidate must expose the same original diagnostics"); prepared = owner.take_prepared(); break; }
            Ok(ArtifactStoreOneItemPreparationStep::Progress(_, progress)) => { assert!(progress.fits(grant.retained_grant()), "receipt {progress:?} exceeds {grant:?}"); retained += progress.retained_capacity_bytes; live += progress.retained_capacity_bytes; peak = peak.max(live); live = live.saturating_sub(progress.released_bytes); idle = 0; }
            Ok(ArtifactStoreOneItemPreparationStep::Blocked) => { idle += 1; if idle >= 64 { owner.cancel(); owner.begin_close(); close(&mut owner, &mut receiver, grant.retained_grant()); drop(owner); receiver.finish(); drain_registry(registry, &root); drain_root(root);std::panic::panic_any(Stall); } }
            Err(error) => { refused = Some(error); break; }
        }
    }
    let outcome = match (prepared, refused) {
        (Some(prepared), _) => {
            let outcome = Outcome::Completed { post: prepared.post_snapshot().as_ref().plain(), inverse: prepared.edit().inverse.iter().cloned().collect(), turns, retained, peak, messages: prepared.outcome_messages().to_vec() };
            let (mut retirement, progress) = prepared.admit_retirement(mutation_retirement, snapshot_retirement, grant.retained_grant()).map_err(|(error, ..)| error).unwrap();
            assert!(progress.fits(grant.retained_grant()));
            for turn in 0..100_000 {
                if retirement.terminal_is_empty() { break; }
                let copy = retirement.next_copy_byte_demand().unwrap();
                let quoted = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: retirement.next_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: retirement.next_release_byte_demand().unwrap(), maximum_depth: retirement.next_depth_demand().unwrap() };
                assert!(close_into_step(&mut *retirement,quoted.maximum_copy_bytes,quoted).fits(quoted));
                assert!(turn < 99_999, "prepared original owners must reach typed terminal closure");
            }
            assert!(retirement.terminal_is_empty());
            outcome
        },
        (None, Some(error)) => Outcome::Refused(error),
        (None, None) => Outcome::Cancelled,
    };
    owner.begin_close();
    close(&mut owner, &mut receiver, grant.retained_grant());
    assert_eq!(observe(|| drop(owner)).1.requested_bytes, 0);
    receiver.finish();
    drain_registry(registry, &root); drain_root(root);
    outcome
}

fn close<P>(owner: &mut Box<dyn ArtifactStoreOneItemPreparation<P, DocumentMutation>>, receiver: &mut Receiver, grant: RetainedCloneGrant) {
    let mut last=None;
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { return; }
        if owner.has_pending_receiving_recovery() {
            let demand = owner.pending_receiving_demand().expect("pending semantic cancellation has a native quote");
            receiver.recover(grant, demand, |control| owner.finish_receiving_recovery(grant.maximum_copy_bytes, control)).unwrap();
            continue;
        }
        let copy = owner.next_close_copy_byte_demand().unwrap();
        let quote = ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: owner.next_close_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: owner.next_close_release_byte_demand().unwrap(), maximum_depth: owner.next_close_depth_demand().unwrap() };
        let step = receiver.retire(quote.retained_grant(), |effect, control| match control.with_original_close(|original| Ok::<_, ValueError>(owner.close_original_step(original, effect))) {
            Ok(poll) => poll,
            Err(error) => semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Err(error.into()), work: 0 }),
        }).unwrap();
        last=Some((quote,step.progress()));
        assert!(step.progress().fits(quote.retained_grant()), "close receipt {:?} exceeds its quote {quote:?}", step.progress());
    }
    panic!("preparation did not close under its quoted grants: last={last:?}, checkpoint={:?}",owner.checkpoint());
}

fn completed(outcome: Outcome) -> (PlainDocument, Vec<DocumentMutation>, usize) {
    match outcome { Outcome::Completed { post, inverse, turns, .. } => (post, inverse, turns), Outcome::Cancelled => panic!("cancelled"), Outcome::Refused(error) => panic!("refused: {error}") }
}

fn floor(build: &dyn Fn() -> (Document, DocumentMutation)) -> usize {
    static HOOK: std::sync::Once = std::sync::Once::new();
    HOOK.call_once(|| { let previous = std::panic::take_hook(); std::panic::set_hook(Box::new(move |info| { if !info.payload().is::<Stall>() { previous(info) } })); });
    let mut copy = 1usize;
    loop {
        if matches!(catch_unwind(AssertUnwindSafe(|| prepare(build, grant(copy, WIDE), None))), Ok(Outcome::Completed { .. })) { return copy; }
        copy *= 2;
        assert!(copy <= 1 << 24, "no copy grant completes the case");
    }
}

#[test]
fn mutation_apply_prepares_structural_edits_with_ordered_inverse_rows() {
    let policy = fixture();
    let base = plain_document_json(&policy["base"]);
    for case in policy["cases"].as_array().unwrap() {
        let build = || (document_from_plain(base.clone()), mutation(&case["mutation"]));
        let floor = floor(&build);
        let mut turns = Vec::new();
        for copy in [floor, floor + 7, WIDE] {
            let (post, inverse, count) = completed(prepare(&build, grant(copy, WIDE), None));
            assert_eq!(pairs(&post), case["post"], "post of {} at copy {copy}", case["name"]);
            assert_eq!(inverse, rows(&case["inverse"]), "inverse rows of {} at copy {copy}", case["name"]);
            let restored = inverse.into_iter().fold(post, |current, row| completed(prepare(&|| (document_from_plain(current.clone()), row.clone()), grant(copy, WIDE), None)).0);
            assert_eq!(restored, base, "ordered inverse rows restore the base for {}", case["name"]);
            turns.push(count);
        }
        for cancel_at in policy["cancelAt"].as_array().unwrap().iter().map(|turn| turn.as_u64().unwrap() as usize) {
            let outcome = prepare(&build, grant(floor, WIDE), Some(cancel_at));
            assert_eq!(matches!(outcome, Outcome::Completed { .. }), cancel_at >= turns[0], "cancel at {cancel_at} of {} turns for {}", turns[0], case["name"]);
        }
    }
}

#[test]
fn mutation_apply_wire_values_round_trip_through_the_value_contract() {
    let policy = fixture();
    for case in policy["cases"].as_array().unwrap() {
        let original = mutation(&case["mutation"]);
        assert_eq!(DocumentMutation::from_value(original.to_value()).unwrap(), original);
        assert_eq!(<DocumentMutation as OpBinary>::decode_op(&original.encode_op().unwrap()).unwrap(), original);
    }
}

#[derive(semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned,semio_framework_value::RetainedClone,semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
struct ScalarConfig{value:i64}
impl semio_os_store_snapshot_clone::config_apply::ConfigApplyMutation<i64> for ScalarConfig{
    fn exchange(self,post:&mut i64)->Result<Self,(ValueError,Self)>{Ok(Self{value:std::mem::replace(post,self.value)})}
}

#[test]
fn config_apply_reaches_prepared_with_independent_scalar_owner(){
 let mut _original_receiving_callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;
 let mut _original_receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1usize<<30,&mut _original_receiving_callback);
    let law:Value=serde_json::from_str(include_str!("./🧫️fixtures/🚦️admission/🔣️.json")).unwrap();
    let base=law["base"].as_i64().unwrap();let expected=base+law["diff"].as_i64().unwrap();
    let root=Arc::new(base);let registry=SnapshotReadRegistryHandle::new();let lease=registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_|panic!("scalar config source lease"));
    let authority=Arc::new(ArtifactStoreOneItemLiveAuthority::mint(semio_framework_job::OperationId(1),semio_framework_job::Generation(1),[0;32],0,1,semio_os_spr::HybridLogicalTimestamp::new(1,0),"actor".into(),None,None,None));
    let mutations:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<ScalarConfig>>=Arc::new(OwnedValueRetirementFactory::<ScalarConfig>::default());
    let snapshots:Arc<dyn semio_framework_value::SnapshotRetirementFactory<i64>>=Arc::new(SharedValueRetirementFactory::<i64>::default());
    let request=ArtifactStoreOneItemPreparationRequest{operation:semio_framework_job::OperationId(1),generation:semio_framework_job::Generation(1),base_revision:[0;32],lane:HistoryLane::Document,authority,base:SnapshotRead::new(Arc::clone(&root),lease),mutation:ScalarConfig{value:expected},mutation_retirement:Arc::clone(&mutations),snapshot_retirement:Arc::clone(&snapshots)};
    let factory=semio_os_store_snapshot_clone::config_apply::config_apply_preparation_factory::<i64,ScalarConfig>();
    let limits=&law["configPreparation"];
    let limit=|name:&str|limits[name].as_u64().unwrap() as usize;
    let policy=ArtifactStoreOneItemGrant{maximum_items:1,maximum_copy_bytes:limit("maximumCopyBytes"),maximum_capacity_bytes:limit("maximumCapacityBytes"),maximum_release_bytes:limit("maximumReleaseBytes"),maximum_depth:limit("maximumDepth")};
    let(mut owner,receipt)=factory.begin(request,policy).unwrap_or_else(|_|panic!("scalar config birth"));assert!(receipt.fits(policy.retained_grant()));
    let mut prepared=None;let mut blocked=0;let mut receiver=Receiver::new(policy.retained_grant());
    for _ in 0..limit("maximumTurns"){
        match receiver.run(policy.retained_grant(),|control|owner.advance(policy.maximum_copy_bytes,policy,control)).unwrap(){
            ArtifactStoreOneItemPreparationStep::Prepared(..)=>{prepared=owner.take_prepared();break;},
            ArtifactStoreOneItemPreparationStep::Progress(_,receipt)=>{assert!(receipt.fits(policy.retained_grant()));blocked=0;},
            ArtifactStoreOneItemPreparationStep::Blocked=>{blocked+=1;assert!(blocked<limit("maximumConsecutiveBlocked"),"funded Config stalled at {:?}",owner.checkpoint());},
        }
    }
    let prepared=prepared.expect("scalar config prepared");assert_eq!(**prepared.post_snapshot(),expected);assert_eq!(prepared.edit().inverse.get(0).unwrap().value,base);assert_eq!(*root,base);
    let(mut ticket,receipt)=prepared.admit_retirement(mutations,snapshots,policy.retained_grant()).unwrap_or_else(|_|panic!("scalar config candidate retirement"));assert!(receipt.fits(policy.retained_grant()));
    for _ in 0..100000{
        if ticket.terminal_is_empty(){break;}let copy=ticket.next_copy_byte_demand().unwrap();let quote=semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:ticket.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:ticket.next_release_byte_demand().unwrap(),maximum_depth:ticket.next_depth_demand().unwrap()};assert!(close_into_step(&mut *ticket,quote.maximum_copy_bytes,quote).fits(quote));
    }
    assert!(ticket.terminal_is_empty());owner.begin_close();
    for _ in 0..100000{
        if owner.terminal_is_empty(){break;}let copy=owner.next_close_copy_byte_demand().unwrap();let quote=ArtifactStoreOneItemGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_close_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_close_release_byte_demand().unwrap(),maximum_depth:owner.next_close_depth_demand().unwrap()};assert!(effect::settled(effect::with_effect(quote.retained_grant(),effect::CPU,|e|owner.close_step(e)).0).result.unwrap().progress().fits(quote.retained_grant()));
    }
    assert!(owner.terminal_is_empty());assert_eq!(observe(||drop(owner)).1.requested_bytes,0);receiver.finish();drain_registry(registry, &root); drain_root(root);
}
/// 🚦️ Diagnostic admission preserves every original row and refuses a valid nonempty hostile diff before writes.



/// ♻️ Decided inverse cancellation uses the supplied issuer without touching the immutable before projection.


/// 🎬️ Prefix, ordinary history and policy merge preserve the same semantic refusal and original row.
#[test]
fn replay_diagnostics_decide_before_inverse_and_application() {
    use semio_os_store_replay::{apply_outcome, fold_operation};
    let law: Value = serde_json::from_str(include_str!("./🧫️fixtures/🚦️admission/🔣️.json")).unwrap();
    let original = plain_document_json(&fixture()["base"]);
    for case in law["cases"].as_array().unwrap() {
        let mutation = DocumentMutation::Diagnostic { level: case["level"].as_str().unwrap().into(), code: case["code"].as_str().unwrap().into(), message: case["message"].as_str().unwrap().into() };
        let expected = mutation.diff(&original).stamp_op_index(0).messages().to_vec();
        APPLY_CALLS.set(0);
        let (initial, initial_messages) = semio_os_vcs::apply_mutation(&original, &mutation).unwrap();
        assert_eq!(initial_messages, mutation.diff(&original).messages());
        assert_eq!(APPLY_CALLS.get(), 1, "apply_mutation stays policy-agnostic: callers gate on the returned diagnostics");
        assert_eq!(initial.nodes[0].text, "diagnostic applied");
        APPLY_CALLS.set(0);
        let (folded, messages) = fold_operation(&original, &mutation, 0);
        assert_eq!(folded.is_some(), case["applied"].as_bool().unwrap());
        assert_eq!(messages, expected);
        assert_eq!(APPLY_CALLS.get(), case["applyCalls"].as_u64().unwrap() as usize);
        APPLY_CALLS.set(0);
        let (built, outcome) = apply_outcome(&original, mutation.diff(&original).stamp_op_index(0));
        assert_eq!(outcome.messages(), expected);
        assert_eq!(APPLY_CALLS.get(), case["applyCalls"].as_u64().unwrap() as usize);
        if !case["applied"].as_bool().unwrap() { assert_eq!(built, original); assert!(outcome.diff().ops.is_empty()); }
    }
}

/// 🛑️ Cancellation retires a decided delta and diagnostics without executing an inverse or applier.


#[derive(Clone, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
struct ScalarDiff { delta: i64 }

impl DiffAlgebra<i64> for ScalarDiff {
    fn is_empty(&self) -> bool { self.delta == 0 }
}
impl ColdDiffAlgebra<i64> for ScalarDiff {
    fn inverse(&self, _: &i64) -> Self { INVERSE_CALLS.set(INVERSE_CALLS.get() + 1); Self { delta: -self.delta } }
}

impl MutationDiff<i64> for ScalarDiff {
    fn retire_cold(self){DIFF_RETIRES.set(DIFF_RETIRES.get()+1);}
}
impl ColdMutationDiff<i64> for ScalarDiff {
    fn absorb(&mut self, other: Self) { self.delta += other.delta; }

    fn apply(&self, post: &mut i64, _: ApplyCapability) -> MutationApplyResult<()> { APPLY_CALLS.set(APPLY_CALLS.get() + 1); *post += self.delta; Ok(()) }
}

impl ColdMutation<i64> for DocumentMutation {
    type ReferenceDiff=ScalarDiff;
    fn diff(&self,_:&i64)->MutationOutcome<ScalarDiff>{DIFF_CALLS.set(DIFF_CALLS.get()+1);MutationOutcome::new(ScalarDiff::default())}
    fn inverse(&self,base:&i64)->Result<Vec<Self>,ValueError>{
        INVERSE_CALLS.set(INVERSE_CALLS.get()+1);
        match self{Self::Insert{index,..}if *index<=*base as usize=>Ok(Vec::new()),_=>Err(out_of_range())}
    }
}

/// 🧮️ The typed native decision produces the exact portable scalar projection and call counts independently verified by SQLite.
#[test]
fn mutation_apply_admission_scalar_fixture_matches_independent_oracle() {
    let law: Value = serde_json::from_str(include_str!("./🧫️fixtures/🚦️admission/🔣️.json")).unwrap();
    let base = law["base"].as_i64().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let mutation = DocumentMutation::Diagnostic { level: case["level"].as_str().unwrap().into(), code: case["code"].as_str().unwrap().into(), message: case["message"].as_str().unwrap().into() };
        let outcome = mutation.diff(&plain_document_json(&fixture()["base"])).stamp_op_index(0).map(|_| ScalarDiff { delta: law["diff"].as_i64().unwrap() });
        let expected = outcome.messages().to_vec();
        let mut post = base;
        APPLY_CALLS.set(0); INVERSE_CALLS.set(0);
        let messages = match outcome.admit() {
            protocol::MutationAdmission::Admitted(outcome) => {
                let (diff, messages) = outcome.into_parts();
                let _inverse = diff.inverse(&base);
                protocol::apply_diff_cold_into(&diff, &mut post).unwrap();
                messages
            }
            protocol::MutationAdmission::Refused(outcome) => outcome.into_parts().1,
        };
        assert_eq!(messages, expected);
        assert_eq!(post, case["post"].as_i64().unwrap());
        assert_eq!(APPLY_CALLS.get(), case["applyCalls"].as_u64().unwrap() as usize);
        assert_eq!(INVERSE_CALLS.get(), case["inverseCalls"].as_u64().unwrap() as usize);
    }
}

/// 📤️ The complete structural preparation transfers admitted original diagnostics into its sealed candidate.
#[test]
fn paged_preparation_preserves_original_admitted_diagnostics_until_typed_retirement() {
    let law: Value = serde_json::from_str(include_str!("./🧫️fixtures/🚦️admission/🔣️.json")).unwrap();
    let original = plain_document_json(&fixture()["base"]);
    for case in law["cases"].as_array().unwrap() {
        let mutation = DocumentMutation::Diagnostic { level: case["level"].as_str().unwrap().into(), code: case["code"].as_str().unwrap().into(), message: case["message"].as_str().unwrap().into() };
        let actual = prepare(&|| (document_from_plain(original.clone()), mutation.clone()), grant(1 << 16, WIDE), None);
        if case["applied"].as_bool().unwrap() {
            let Outcome::Completed { post, messages, .. } = actual else { panic!("admitted original outcome must seal") };
            assert_eq!(post.nodes[0].text, "diagnostic applied");
            assert_eq!(messages.len(), 1, "sealed candidate must preserve original diagnostics");
            let mut expected = case.as_object().unwrap().clone();
            for key in ["applied", "post", "applyCalls", "inverseCalls"] { expected.remove(key); }
            let wire: Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&messages[0])).unwrap();
            assert_eq!(wire, Value::Object(expected));
        } else { assert!(matches!(actual, Outcome::Refused(_)), "refused original outcome cannot seal"); }
    }
}

/// 🌀️ A provider receipt refusal keeps every returned inverse in its exact installed issuer custody.
#[test]
fn paged_invalid_edit_receipt_retires_returned_inverse_with_original_issuer() {
    use paged::{PagedOneItemEdit,PagedOneItemEditStep,PagedOneItemPreparationFactory};
    use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress};
    #[derive(Default)]
    struct InvalidReceiptEdit{last_work:u64}
    impl PagedOneItemEdit<Document,DocumentMutation> for InvalidReceiptEdit {
        const PREFIX:&'static str="invalid-receipt-test";
        fn recognizes(_:&DocumentMutation)->bool { true }
        fn preflight(_:&DocumentMutation)->Result<usize,String> { Ok(1) }
        fn post_mode(&self)->semio_framework_value_snapshot_projection::snapshot_projection::post::PagedOneItemPostMode{semio_framework_value_snapshot_projection::snapshot_projection::post::PagedOneItemPostMode::Mutable}
        fn advance_demands(&self,_before:semio_framework_value::retained_clone::RetainedCloneRef<'_,Document>,_mutation:semio_framework_value::retained_clone::RetainedCloneRef<'_,DocumentMutation>,_post:semio_framework_value_snapshot_projection::snapshot_projection::post::PagedOneItemPostRead<'_,Document>,_body:usize,_maximum_work_units:u64)->Result<semio_framework_value::RetirementDemand,ValueError>{Ok(semio_framework_value::RetirementDemand{depth:1,..Default::default()})}
        fn advance(&mut self,_before:semio_framework_value::retained_clone::RetainedCloneRef<'_,Document>,_mutation:semio_framework_value::retained_clone::RetainedCloneRef<'_,DocumentMutation>,post:semio_framework_value_snapshot_projection::snapshot_projection::post::PagedOneItemPost<'_,Document>,body:usize,grant:RetainedCloneGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<PagedOneItemEditStep<DocumentMutation>,semio_framework_value::OriginalReceivingPrimary> {
            self.last_work=0;
            if grant.maximum_items==0{return Ok(PagedOneItemEditStep::Progress(Default::default()));}
            let post=post.mutable()?;
            self.last_work=1;
            let inverse=vec![DocumentMutation::SetText {index:0,text:node_text(post,0).clone()}];
            Ok(PagedOneItemEditStep::CompleteRows(RetainedCloneProgress{copied_items:1,copied_bytes:grant.maximum_copy_bytes+1,..Default::default()},inverse))
        }
        fn last_turn_work(&self)->u64{self.last_work}
        fn has_pending_receiving_recovery(&self)->bool{false}
        fn pending_receiving_demand(&self)->Option<semio_framework_value::RetirementDemand>{None}
        fn pending_receiving_recovery(&mut self)->Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>>{None}
        fn finish_receiving_recovery(&mut self,_:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_,'_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"invalid receipt edit never retains a pending receiving frame").into()),work:0}}
        fn begin_close(&mut self){}
        fn close_demands(&self,_:&Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>>,_:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{Ok(Default::default())}
        fn close_work_demand(&self,_:&Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>>,_:usize)->Result<u64,ValueError>{Ok(0)}
        fn close_step(&mut self,_:&Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{semio_framework_value::RetirementPollExit::settle(effect,Ok(semio_framework_value::retained_clone::RetainedCloneStep::Complete(Default::default())))}
        fn terminal_is_empty(&self)->bool{true}
    }
    let law:Value=serde_json::from_str(include_str!("./🧫️fixtures/♻️inverse-issuer/🔣️.json")).unwrap();
    let original=plain_document_json(&fixture()["base"]);
    let factory:Arc<dyn ArtifactStoreOneItemPreparationFactory<Document,DocumentMutation>>=Arc::new(PagedOneItemPreparationFactory::<Document,DocumentMutation,InvalidReceiptEdit>::default());
    for row in law["cases"].as_array().unwrap() {
        ORIGINAL_ISSUER_RETIRES.set(0);
        let outcome=prepare_with(&factory,&|| (document_from_plain(original.clone()),DocumentMutation::SetText{index:0,text:"new".into()}),grant(1<<16,WIDE),None);
        assert!(matches!(outcome,Outcome::Refused(_)));
        assert_eq!(ORIGINAL_ISSUER_RETIRES.get(),row["expectedIssuerCalls"].as_u64().unwrap()as usize,"returned inverse must use the actual original issuer on receipt refusal");
    }
}

#[path="../../🧪️tests/🔗️source-custody/🦀️.rs"]
mod source_custody;

#[path="../../🧪️tests/❄️cold-replay/🦀️.rs"]
mod cold_replay;

#[path="🧳️semantics/🦀️.rs"] mod retained_semantics;

#[derive(Clone,Copy,semio_framework_value::FactoryPayloadRetirement)]
struct ZstEditOriginal;
#[derive(Clone,Copy,semio_framework_value::FactoryPayloadRetirement)]
struct ZstEditOther;
thread_local!{static OTHER_EDIT_ISSUER_CALLS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
impl semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation> for ZstEditOriginal{fn retire_owned_work_demand(&self,_:&DocumentMutation)->Result<u64,semio_framework_value::ValueError>{Ok(1)}
 fn retirement_birth_bytes(&self,_:&DocumentMutation)->usize{semio_framework_value::owned_retirement_birth_bytes::<DocumentMutation>()}

    fn retire_owned_demands(&self,value:&DocumentMutation)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{semio_framework_value::ArtifactOwnedValueRetirementFactory::<DocumentMutation>::retire_owned_demands(&OwnedValueRetirementFactory::<DocumentMutation>::default(),value)}
    fn retire_owned<'reply>(&self,value:&mut Option<DocumentMutation>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::factory::FactoryProducerReply<'reply,dyn semio_framework_value::ErasedSnapshotRetirement,semio_framework_value::OriginalRetirementFailure>)->semio_framework_value::factory::FactoryProducerReplyComplete<'reply,semio_framework_value::OriginalRetirementFailure>{semio_framework_value::ArtifactOwnedValueRetirementFactory::<DocumentMutation>::retire_owned(&OwnedValueRetirementFactory::<DocumentMutation>::default(),value,effect,reply)}
    fn recover_retire_owned<'reply>(&self,value:&mut Option<DocumentMutation>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::factory::FactoryProducerReply<'reply,dyn semio_framework_value::ErasedSnapshotRetirement,semio_framework_value::OriginalRetirementFailure>)->semio_framework_value::factory::FactoryProducerReplyComplete<'reply,semio_framework_value::OriginalRetirementFailure>{semio_framework_value::ArtifactOwnedValueRetirementFactory::<DocumentMutation>::recover_retire_owned(&OwnedValueRetirementFactory::<DocumentMutation>::default(),value,effect,reply)}

}
impl semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation> for ZstEditOther{fn retire_owned_work_demand(&self,_:&DocumentMutation)->Result<u64,semio_framework_value::ValueError>{Ok(1)}
 fn retirement_birth_bytes(&self,_:&DocumentMutation)->usize{semio_framework_value::owned_retirement_birth_bytes::<DocumentMutation>()}
 fn retire_owned_demands(&self,value:&DocumentMutation)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{semio_framework_value::ArtifactOwnedValueRetirementFactory::<DocumentMutation>::retire_owned_demands(&OwnedValueRetirementFactory::<DocumentMutation>::default(),value)}
 fn retire_owned<'reply>(&self,_:&mut Option<DocumentMutation>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,mut reply:semio_framework_value::factory::FactoryProducerReply<'reply,dyn semio_framework_value::ErasedSnapshotRetirement,semio_framework_value::OriginalRetirementFailure>)->semio_framework_value::factory::FactoryProducerReplyComplete<'reply,semio_framework_value::OriginalRetirementFailure>{OTHER_EDIT_ISSUER_CALLS.set(OTHER_EDIT_ISSUER_CALLS.get()+1);let result=match reply.performed(effect,1){Ok(_)=>Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"foreign zero-sized editor issuer must not receive original inverse rows").into()),Err(error)=>Err(error.into())};reply.complete(semio_framework_value::RetainedWorkOutcome{result,work:1})}
 fn recover_retire_owned<'reply>(&self,_:&mut Option<DocumentMutation>,_:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::factory::FactoryProducerReply<'reply,dyn semio_framework_value::ErasedSnapshotRetirement,semio_framework_value::OriginalRetirementFailure>)->semio_framework_value::factory::FactoryProducerReplyComplete<'reply,semio_framework_value::OriginalRetirementFailure>{reply.pending()}
}
/// 🔑️ Generic editor refusal preserves its original inverse vector before a differently typed same-address issuer can act.

mod quick {
use super::*;
semio_os_store_one_item_batch::paged_one_item::concrete_mutation_apply_preparation_factory!(DocumentPreparationFactory,Document,DocumentMutation);
/// 🏭️ The non-generic concrete factory yields exactly the preparation outcome of the generic factory for the same aggregate.
#[test]
fn concrete_factory_prepares_exactly_like_the_generic_factory() {
    let policy = fixture();
    let base = plain_document_json(&policy["base"]);
    let generic = mutation_apply_preparation_factory::<Document, DocumentMutation>();
    let concrete: Arc<dyn ArtifactStoreOneItemPreparationFactory<Document, DocumentMutation>> = Arc::new(DocumentPreparationFactory::default());
    let build = || (document_from_plain(base.clone()), DocumentMutation::SetText { index: 1, text: "changed".into() });
    let Outcome::Completed { post: expected_post, inverse: expected_inverse, turns: expected_turns, .. } = prepare_with(&generic, &build, grant(1 << 16, WIDE), None) else { panic!("generic run must complete") };
    let Outcome::Completed { post, inverse, turns, .. } = prepare_with(&concrete, &build, grant(1 << 16, WIDE), None) else { panic!("concrete run must complete") };
    assert_eq!((post, inverse, turns), (expected_post, expected_inverse, expected_turns));
}
/// 🔁️ Every pending original reply (decision, preflight, inverse) is recovered exactly once and yields the same typed outcome.
#[test]
fn mutation_apply_recovers_pending_original_replies_exactly_once() {
    use retained_semantics::{RECOVERS,STALL,STALL_INVERSE,STALL_PREFLIGHT};
    let policy = fixture();
    let base = plain_document_json(&policy["base"]);
    let factory = mutation_apply_preparation_factory::<Document, DocumentMutation>();
    let build = || (document_from_plain(base.clone()), DocumentMutation::SetText { index: 1, text: "changed".into() });
    let Outcome::Completed { post: expected_post, inverse: expected_inverse, turns: plain_turns, .. } = prepare_with(&factory, &build, grant(1 << 16, WIDE), None) else { panic!("plain run must complete") };
    assert_eq!(RECOVERS.get(), 0);
    STALL.set(true);STALL_INVERSE.set(true);STALL_PREFLIGHT.set(true);
    let Outcome::Completed { post, inverse, turns, .. } = prepare_with(&factory, &build, grant(1 << 16, WIDE), None) else { panic!("stalled run must complete") };
    assert_eq!((post, inverse), (expected_post, expected_inverse));
    assert_eq!(RECOVERS.get(), 3);
    assert!(!STALL.get() && !STALL_INVERSE.get() && !STALL_PREFLIGHT.get());
    assert!(turns > plain_turns);
}
/// 🛟 Successful edits retain and recover the same original plan-close frame before ordinary retirement.
#[test]
fn mutation_apply_recovers_original_plan_close_after_success() {
    use retained_semantics::{ORIGINAL_CLOSE, ORIGINAL_CLOSE_RECOVERS, STALL_ORIGINAL_CLOSE};
    let policy = fixture();
    let base = plain_document_json(&policy["base"]);
    let factory = mutation_apply_preparation_factory::<Document, DocumentMutation>();
    let build = || (document_from_plain(base.clone()), DocumentMutation::SetText { index: 1, text: "changed".into() });
    let Outcome::Completed { post: expected_post, inverse: expected_inverse, .. } = prepare_with(&factory, &build, grant(1 << 16, WIDE), None) else { panic!("baseline must complete") };
    ORIGINAL_CLOSE_RECOVERS.set(0); STALL_ORIGINAL_CLOSE.set(true); ORIGINAL_CLOSE.set(true);
    let outcome = prepare_with(&factory, &build, grant(1 << 16, WIDE), None);
    ORIGINAL_CLOSE.set(false);
    let Outcome::Completed { post, inverse, .. } = outcome else { panic!("original plan close must recover and complete") };
    assert_eq!((post, inverse), (expected_post, expected_inverse));
    assert!(!STALL_ORIGINAL_CLOSE.get());
    assert_eq!(ORIGINAL_CLOSE_RECOVERS.get(), 1);
}

/// 🛟 Cancelling while an original semantic or inverse reply is pending drives that recovery before the owners close.
#[test]
fn mutation_apply_cancels_pending_original_semantic_replies_through_recovery() {
    use retained_semantics::{RECOVERS, STALL, STALL_INVERSE};
    let policy = fixture();
    let base = plain_document_json(&policy["base"]);
    let build = || (document_from_plain(base.clone()), DocumentMutation::SetText { index: 1, text: "changed".into() });
    let factory = mutation_apply_preparation_factory::<Document, DocumentMutation>();
    let mutation = DocumentMutation::SetText { index: 1, text: "changed".into() };
    let begin = factory.begin_demand(&mutation, HistoryLane::Document).expect("begin demand");
    let copy = factory.begin_copy_byte_demand(&mutation, HistoryLane::Document).expect("copy demand");
    for (semantic, inverse) in [(true, false), (false, true)] {
        RECOVERS.set(0);
        STALL.set(semantic);
        STALL_INVERSE.set(inverse);
        let outcome = prepare_until(&factory, &build, grant(copy.max(1 << 16), begin.capacity_bytes.max(WIDE)), |_, owner| !(STALL.get() || STALL_INVERSE.get()) && owner.has_pending_receiving_recovery());
        STALL.set(false);
        STALL_INVERSE.set(false);
        assert!(matches!(outcome, Outcome::Cancelled), "stall ({semantic},{inverse}) must cancel through recovery");
        assert_eq!(RECOVERS.get(), 1);
    }
}

/// 🛟 Recovers the interrupted preflight on its original Source before cancelling the edit.
#[test]
fn mutation_apply_cancels_pending_original_preflight() {
    use retained_semantics::{RECOVERS, STALL_PREFLIGHT};
    let policy = fixture();
    let base = plain_document_json(&policy["base"]);
    let build = || (document_from_plain(base.clone()), DocumentMutation::SetText { index: 1, text: "changed".into() });
    let factory = mutation_apply_preparation_factory::<Document, DocumentMutation>();
    APPLY_CALLS.set(0);
    INVERSE_CALLS.set(0);
    RECOVERS.set(0);
    STALL_PREFLIGHT.set(true);
    let mutation = DocumentMutation::SetText { index: 1, text: "changed".into() };
    let begin = factory.begin_demand(&mutation, HistoryLane::Document).expect("pending cancellation begin demand");
    let copy = factory.begin_copy_byte_demand(&mutation, HistoryLane::Document).expect("pending cancellation copy demand");
    let outcome = prepare_until(&factory, &build, grant(copy.max(1 << 16), begin.capacity_bytes.max(WIDE)), |_, owner| {
        !STALL_PREFLIGHT.get() && owner.has_pending_receiving_recovery()
    });
    match outcome { Outcome::Cancelled => {}, Outcome::Refused(error) => panic!("pending preflight was refused before cancellation: {error:?}"), Outcome::Completed { turns, .. } => panic!("pending preflight completed without cancellation after {turns} turns; stalled={}, recovered={}", STALL_PREFLIGHT.get(), RECOVERS.get()) }
    assert_eq!(RECOVERS.get(), 1);
    assert_eq!(APPLY_CALLS.get(), 0);
    assert_eq!(INVERSE_CALLS.get(), 0);
}

#[test]
fn mutation_apply_prepares_single_text_replacement() {
    let policy = fixture();
    let base = plain_document_json(&policy["base"]);
    let factory = mutation_apply_preparation_factory::<Document, DocumentMutation>();
    let build = || (document_from_plain(base.clone()), DocumentMutation::SetText { index: 1, text: "changed".into() });
    let Outcome::Completed { post, inverse, .. } = prepare_with(&factory, &build, grant(1 << 16, WIDE), None) else { panic!("mutation apply must complete") };
    let tiny = PlainDocument { title: String::new(), nodes: vec![PlainNode { id: "a".into(), text: "b".into() }] };
    let Outcome::Completed { .. } = prepare_with(&factory, &|| (document_from_plain(tiny.clone()), DocumentMutation::SetText { index: 0, text: "c".into() }), grant(1 << 16, WIDE), None) else { panic!("tiny must complete") };
    assert_eq!(post.nodes[1].text, "changed");
    assert_eq!(inverse, vec![DocumentMutation::SetText { index: 1, text: "beta é".into() }]);
}
#[test]
fn mutation_apply_refuses_semantic_errors_and_closes() {
    let policy = fixture();
    let base = plain_document_json(&policy["base"]);
    for bad in [DocumentMutation::Remove { index: 9 }, DocumentMutation::SetText { index: 9, text: "x".into() }, DocumentMutation::RemoveRange { start: 3, count: 2 }, DocumentMutation::Insert { index: 9, id: "x".into(), text: "x".into() }] {
        let outcome = prepare(&|| (document_from_plain(base.clone()), bad.clone()), grant(1 << 16, WIDE), None);
        assert!(matches!(outcome, Outcome::Refused(_)), "{bad:?} must be refused");
    }
}
#[test]
fn mutation_apply_diagnostics_gate_atomic_publication() {
    let mut _original_receiving_callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;
    let mut _original_receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(WIDE*1024,&mut _original_receiving_callback);
    use paged::PagedOneItemEdit;
    use paged::PagedOneItemEditStep;
    use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
    let law: Value = serde_json::from_str(include_str!("./🧫️fixtures/🚦️admission/🔣️.json")).unwrap();
    let original = plain_document_json(&fixture()["base"]);
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WIDE, maximum_capacity_bytes: WIDE, maximum_release_bytes: WIDE, maximum_depth: 4096 };
    for case in law["cases"].as_array().unwrap() {
        let mutation = DocumentMutation::Diagnostic { level: case["level"].as_str().unwrap().into(), code: case["code"].as_str().unwrap().into(), message: case["message"].as_str().unwrap().into() };
        let mut owner = paged::MutationApplyEdit::<Document, DocumentMutation>::default();
        let mut receiver = Receiver::new(grant);
        let mut before_source=OriginalSource::new(document_from_plain(original.clone()));
        let mut mutation_source=OriginalSource::new(mutation.clone());
        let issuer:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>>=Arc::new(OwnedValueRetirementFactory::<DocumentMutation>::default());
        let mut post = PostFixture::new(document_from_plain(original.clone()));
        APPLY_CALLS.set(0); INVERSE_CALLS.set(0); DIFF_CALLS.set(0);
        let (applied, messages) = loop {
            match step_edit(&mut receiver,&mut owner,&before_source,&mutation_source,&mut post,grant).unwrap() {
                PagedOneItemEditStep::CompleteOutcome(_, rows, messages) => { assert_eq!(rows, vec![DocumentMutation::SetText { index: 0, text: original.nodes[0].text.clone() }]); break (true, messages) },
                PagedOneItemEditStep::RefusedOutcome(_, messages) => break (false, messages),
                PagedOneItemEditStep::Progress(_) => {},
                _ => panic!("diagnostic outcome must retain original messages"),
            }
        };
        assert_eq!(APPLY_CALLS.get(), case["applyCalls"].as_u64().unwrap() as usize);
        assert_eq!(INVERSE_CALLS.get(), case["inverseCalls"].as_u64().unwrap() as usize);
        assert_eq!(DIFF_CALLS.get(), 1);
        assert_eq!(applied, case["applied"].as_bool().unwrap());
        assert_eq!(messages.len(), 1);
        let actual: Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&messages[0])).unwrap();
        let mut expected = case.as_object().unwrap().clone();
        for key in ["applied", "post", "applyCalls", "inverseCalls"] { expected.remove(key); }
        assert_eq!(actual, Value::Object(expected));
        if applied { assert_eq!(node_text(&post,0), "diagnostic applied"); } else { assert_eq!(plain_document(&*post), original); }
        let mut ledger = protocol::MutationMessageLedgerRetirement::new(String::new(), messages);
        while !matches!(ledger.close_step(grant).unwrap(), RetainedCloneStep::Complete(_)) {}
        owner.begin_close();
        while !matches!(effect::settled(effect::with_effect(grant,effect::CPU,|e|owner.close_step(&issuer,e)).0).result.unwrap(), RetainedCloneStep::Complete(_)) {}
        assert!(owner.terminal_is_empty());
        receiver.finish();
        drain_fixture(post.into_inner());before_source.close();mutation_source.close();
    }
}
#[test]
fn mutation_apply_inverse_cancellation_uses_original_factory() {
    let mut _original_receiving_callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;
    let mut _original_receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(WIDE*1024,&mut _original_receiving_callback);
    use paged::{PagedOneItemEdit, PagedOneItemEditStep};
    use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
    let law: Value = serde_json::from_str(include_str!("./🧫️fixtures/♻️inverse-cancellation/🔣️.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let original = plain_document_json(&law["base"]);
        let mutation = mutation(&law["mutation"]);
        let mut before_source = OriginalSource::new(document_from_plain(original.clone()));
        let mut mutation_source = OriginalSource::new(mutation);
        let issuer:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>> = Arc::new(OriginalMutationIssuer);
        let mut post = PostFixture::new(document_from_plain(original.clone()));
        let mut owner = paged::MutationApplyEdit::<Document, DocumentMutation>::default();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WIDE, maximum_capacity_bytes: WIDE, maximum_release_bytes: WIDE, maximum_depth: 4096 };
        let mut receiver = Receiver::new(grant);
        ORIGINAL_ISSUER_RETIRES.set(0); APPLY_CALLS.set(0); INVERSE_CALLS.set(0);
        let boundary=case["boundary"].as_str().unwrap();
        for turn in 0..10000 {
            if match boundary{"decision"=>owner.stage()==paged::test_support::Stage::Source,"source-publication"=>owner.source_publication_pending(),"inverse"=>owner.stage()==paged::test_support::Stage::Commit,_=>unreachable!()}{break;}
            assert!(turn<9999,"retained semantic boundary was not reached");
            assert!(matches!(step_edit(&mut receiver, &mut owner, &before_source, &mutation_source, &mut post, grant).unwrap(), PagedOneItemEditStep::Progress(_)));
        }
        assert_eq!(owner.inverse_rows().map_or(0, <[DocumentMutation]>::len), case["inverseRows"].as_u64().unwrap() as usize);
        owner.begin_close();
        while !owner.terminal_is_empty() {
            let demand = owner.close_demands(&issuer, WIDE).unwrap();
            let quote = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let step = effect::settled(effect::with_effect(quote,effect::CPU,|e|owner.close_step(&issuer, e)).0).result.unwrap();
            assert!(step.progress().fits(quote));
            if matches!(step, RetainedCloneStep::Complete(_)) { assert!(owner.terminal_is_empty()); }
        }
        assert_eq!(plain_document(&*post), original);
        assert_eq!(node_text(&post,0), case["postText"].as_str().unwrap());
        assert_eq!(plain_document(before_source.borrow().get()), original);
        assert_eq!(APPLY_CALLS.get(), 0);
        assert_eq!(ORIGINAL_ISSUER_RETIRES.get(), case["issuerCalls"].as_u64().unwrap() as usize);
        receiver.finish();
        drain_fixture(post.into_inner());before_source.close();mutation_source.close();
    }
}
#[test]
fn mutation_apply_cancellation_after_decision_preserves_base() {
    let mut _original_receiving_callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;
    let mut _original_receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(WIDE*1024,&mut _original_receiving_callback);
    use paged::{PagedOneItemEdit, PagedOneItemEditStep};
    use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
    let mut post = PostFixture::new(document(&fixture()["base"]));
    let original = plain_document(&*post);
    let mutation = DocumentMutation::Diagnostic { level: "warning".into(), code: "mutation.partial".into(), message: "retained warning".into() };
    let mut before_source=OriginalSource::new(document_from_plain(original.clone()));
    let mut mutation_source=OriginalSource::new(mutation.clone());
    let issuer:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>>=Arc::new(OwnedValueRetirementFactory::<DocumentMutation>::default());
    let mut owner = paged::MutationApplyEdit::<Document, DocumentMutation>::default();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WIDE, maximum_capacity_bytes: WIDE, maximum_release_bytes: WIDE, maximum_depth: 4096 };
    let mut receiver = Receiver::new(grant);
    APPLY_CALLS.set(0); INVERSE_CALLS.set(0); DIFF_CALLS.set(0);
    for turn in 0..10000 {
        if owner.stage() == paged::test_support::Stage::Source { break; }
        assert!(turn < 9999, "original typed decision boundary was not reached");
        assert!(matches!(step_edit(&mut receiver,&mut owner,&before_source,&mutation_source,&mut post,grant).unwrap(), PagedOneItemEditStep::Progress(_)));
    }
    owner.begin_close();
    while !owner.terminal_is_empty() {
        let demand = owner.close_demands(&issuer,WIDE).unwrap();
        let quote = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let step = effect::settled(effect::with_effect(quote,effect::CPU,|e|owner.close_step(&issuer,e)).0).result.unwrap();
        assert!(step.progress().fits(quote));
        if matches!(step, RetainedCloneStep::Complete(_)) { assert!(owner.terminal_is_empty()); }
    }
    assert_eq!(plain_document(&*post), original);
    assert_eq!((DIFF_CALLS.get(), INVERSE_CALLS.get(), APPLY_CALLS.get()), (1, 0, 0));
    receiver.finish();
    drain_fixture(post.into_inner());before_source.close();mutation_source.close();
}
#[test]
fn mutation_apply_rejects_same_data_different_method_table_inverse_issuer(){
    let mut _original_receiving_callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;
    let mut _original_receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(WIDE*1024,&mut _original_receiving_callback);
 use paged::{PagedOneItemEdit,PagedOneItemEditStep};use semio_framework_value::retained_clone::RetainedCloneGrant;
 let manifest=std::path::Path::new(env!("CARGO_MANIFEST_DIR"));let root=manifest.ancestors().find(|p|p.join(".🧬semio").is_dir()&&p.join("🧰️framework").is_dir()).expect("native fixture repository root");let law:Value=serde_json::from_str(&std::fs::read_to_string(root.join("🧰️framework/🔨️modules/🌱️value/♻️retirement/🏭️factory/📋️vector/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()).unwrap();let law=&law["issuerAlias"];let index=law["pendingId"].as_u64().unwrap()as usize;
 let original_issuer:&Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>>=&(Arc::new(ZstEditOriginal) as Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>>);let foreign:&Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>>=&(Arc::new(ZstEditOther) as Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>>);OTHER_EDIT_ISSUER_CALLS.set(0);
 let original=plain_document_json(&fixture()["base"]);let mut before=OriginalSource::new(document_from_plain(original.clone()));let mut input=OriginalSource::new(DocumentMutation::SetText{index,text:"changed".into()});let mut post=PostFixture::new(document_from_plain(original.clone()));let mut owner=paged::MutationApplyEdit::<Document,DocumentMutation>::default();let wide=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:WIDE,maximum_capacity_bytes:WIDE,maximum_release_bytes:WIDE,maximum_depth:4096};let mut receiver=Receiver::new(wide);
 for turn in 0..10000{if owner.stage()==paged::test_support::Stage::Commit{break;}assert!(matches!(step_edit(&mut receiver,&mut owner,&before,&input,&mut post,wide).unwrap(),PagedOneItemEditStep::Progress(_)));assert!(turn<9999);}
 let inverse=owner.inverse_rows().unwrap();let backing=inverse.as_ptr();let text=match &inverse[0]{DocumentMutation::SetText{index:actual,text}=>{assert_eq!(*actual,index);text.as_ptr()},_=>panic!("original inverse shape")};owner.begin_close();let d=owner.close_demands(original_issuer,WIDE).unwrap();let q=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};effect::settled(effect::with_effect(q,effect::CPU,|e|owner.close_step(original_issuer,e)).0).result.unwrap();
 let((poll,heap),_)=effect::with_effect(q,effect::CPU,|e|observe(||owner.close_step(foreign,e)));let result=effect::settled(poll).result;assert!(result.is_err());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(OTHER_EDIT_ISSUER_CALLS.get(),law["providerCalls"].as_u64().unwrap()as usize);let inverse=owner.inverse_rows().unwrap();assert_eq!(inverse.as_ptr(),backing);match &inverse[0]{DocumentMutation::SetText{text:actual,..}=>assert_eq!(actual.as_ptr(),text),_=>panic!("original inverse row changed")};assert_eq!(plain_document(&*post),original);
 for turn in 0..100000{if owner.terminal_is_empty(){break;}let d=owner.close_demands(original_issuer,WIDE).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let s=effect::settled(effect::with_effect(g,effect::CPU,|e|owner.close_step(original_issuer,e)).0).result.unwrap();assert!(s.progress().fits(g));assert!(turn<99999);}
 assert!(owner.terminal_is_empty());receiver.finish();drain_fixture(post.into_inner());before.close();input.close();
}


#[test]
fn mutation_apply_retains_two_turn_source_during_continue_and_cancel() {
    use paged::{PagedOneItemEdit, PagedOneItemEditStep};
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    let law: Value = serde_json::from_str(include_str!("./🧫️fixtures/🔗️publication.json")).unwrap();
    assert_eq!(law["publicationTurns"], 2);
    for case in law["cases"].as_array().unwrap() {
        let original = plain_document_json(&fixture()["base"]);
        let mut before = OriginalSource::new(document_from_plain(original.clone()));
        let mut input = OriginalSource::new(DocumentMutation::SetText { index: 0, text: "changed".into() });
        let mut post = PostFixture::new(document_from_plain(original));
        let mut owner = paged::MutationApplyEdit::<Document, DocumentMutation>::default();
        let issuer: Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<DocumentMutation>> = Arc::new(OwnedValueRetirementFactory::<DocumentMutation>::default());
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WIDE, maximum_capacity_bytes: WIDE, maximum_release_bytes: WIDE, maximum_depth: 4096 };
        let mut receiver = Receiver::new(grant);
        for turn in 0..10000 {
            if owner.source_publication_pending() { break; }
            assert!(turn < 9999, "source destination was not retained");
            assert!(matches!(step_edit(&mut receiver, &mut owner, &before, &input, &mut post, grant).unwrap(), PagedOneItemEditStep::Progress(_)));
        }
        assert_eq!(owner.stage(), paged::test_support::Stage::Source);
        if !case["cancel"].as_bool().unwrap() {
            for turn in 0..10000 {
                if owner.stage() == paged::test_support::Stage::Plan { break; }
                assert!(turn < 9999, "source transfer did not complete");
                assert!(matches!(step_edit(&mut receiver, &mut owner, &before, &input, &mut post, grant).unwrap(), PagedOneItemEditStep::Progress(_)));
            }
        }
        owner.begin_close();
        for turn in 0..100000 {
            if owner.terminal_is_empty() { break; }
            let d = owner.close_demands(&issuer, WIDE).unwrap();
            let quote = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
            let step = effect::settled(effect::with_effect(quote, effect::CPU, |effect| owner.close_step(&issuer, effect)).0).result.unwrap();
            assert!(step.progress().fits(quote));
            assert!(turn < 99999, "source close did not complete");
        }
        assert!(owner.terminal_is_empty());
        receiver.finish();
        drain_fixture(post.into_inner()); before.close(); input.close();
    }
}

}
mod long {
use super::*;
#[test]
fn mutation_apply_admits_large_immutable_documents_with_bounded_changed_paths() {
    let text = "x".repeat(1024);
    let large = PlainDocument { title: "large".into(), nodes: (0..1400).map(|index| PlainNode { id: format!("n{index}"), text: text.clone() }).collect() };
    let build = || (document_from_plain(large.clone()), DocumentMutation::SetText { index: 700, text: "edited".into() });
    let bytes: usize = large.nodes.iter().map(|node| node.id.len() + node.text.len()).sum();
    assert!(bytes > semio_os_store_one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES, "fixture exceeds the one-item cap");
    let factory = mutation_apply_preparation_factory::<Document, DocumentMutation>();
    let probe=DocumentMutation::SetText{index:700,text:"edited".into()};
    let footprint = factory.preflight(&probe, HistoryLane::Document).unwrap();
    assert!(footprint.retained_bytes < 4096 && footprint.is_admissible(), "the footprint counts only the mutation");
    let (post, inverse, _) = completed(prepare(&build, grant(1 << 16, 1 << 26), None));
    assert_eq!(post.nodes[700].text, "edited");
    assert_eq!(post.nodes.len(), 1400);
    assert_eq!(inverse, vec![DocumentMutation::SetText { index: 700, text }]);
    let (bounded,bounded_inverse,_)=completed(prepare(&build,grant(1<<16,1<<20),None));
    assert_eq!(bounded.nodes[700].text,"edited");assert_eq!(bounded.nodes.len(),1400);assert_eq!(bounded_inverse,inverse);
}
}

#[test]
fn post_handback_authenticates_the_moved_original_and_rejects_foreign_post() {
 let mut post=PostFixture::new(String::from("original"));
 let identity=post.borrow().reference_identity();
 post.mutable_read();
 let foreign=String::from("original");
 let (value,witness)=post.access(semio_framework_value_snapshot_projection::snapshot_projection::post::PagedOneItemPostMode::Mutable).unwrap().mutable_with_handback().unwrap();
 let witness=witness.expect("funded original Source handback");
 assert!(witness.matches(identity,value));
 assert!(!witness.matches((identity.0.wrapping_add(1),identity.1,identity.2,identity.3),value));
 assert!(!witness.matches(identity,&foreign));
}
