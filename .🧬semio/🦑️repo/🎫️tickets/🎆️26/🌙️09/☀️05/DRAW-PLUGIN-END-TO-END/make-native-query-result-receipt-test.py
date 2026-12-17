"""🧪 Exercise the exact staged Rust receipt and lane with a controlled owner fixture."""

import hashlib
import json
from pathlib import Path
import sys


stage = Path(sys.argv[2] if len(sys.argv) > 2 else ".cache/drqr")
bases = json.loads((stage / "stage.json").read_bytes())["bases"]
for path, digest in bases.items():
    if stage.name != "drqn": assert hashlib.sha256(Path(path).read_bytes()).hexdigest() == digest, path
registry = next(path for path in bases if "bounded-proof-and-factory-registry" in path)
receipt = next(path for path in bases if path.endswith("🎟️capture/🦀️.rs"))
dispatch = next(path for path in bases if "⌨️typed-command" in path)
registry_body = (stage / "tree" / registry).read_text()
receipt_body = (stage / "tree" / receipt).read_text()
dispatch_body = (stage / "tree" / dispatch).read_text()
lane_begin = registry_body.index("#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub enum ArtifactToolPublicationLane")
lane_end = registry_body.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ArtifactToolPublicationContract", lane_begin)
lane = registry_body[lane_begin:lane_end]
assert "lanes.iter().any(|lane| lane.is_exclusive())" in registry_body
assert "let query_result=matches!(registration.publication_lanes,[semio_plugin_decl_app::tool_contract::ArtifactToolPublicationLane::QueryResult]);" in dispatch_body
body = receipt_body[receipt_body.index("fn decimal_bytes("):]

prefix = r'''
extern crate self as semio_framework;
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
use std::mem::size_of;

#[derive(Clone, Copy)]
pub struct Operation { pub operation: Word, pub generation: Word }
#[derive(Clone, Copy)]
pub struct Word(u64);
#[derive(Default, Debug, Copy, Clone)]
pub struct RetirementDemand { copy_bytes: usize, capacity_bytes: usize, depth: usize, release_bytes: usize }
#[derive(Debug)]
pub struct OriginalTurnFailure;
#[derive(Debug)]
pub struct ValueError;
pub enum ValueRefusalKind { InvariantViolated }
impl ValueError {
    pub fn literal(_: ValueRefusalKind, _: &'static str) -> Self { Self }
}
impl From<ValueError> for OriginalTurnFailure {
    fn from(_: ValueError) -> Self { Self }
}
#[derive(Clone, Copy)]
pub struct OriginalSourceBinding(u64);
impl OriginalSourceBinding {
    fn borrow(cx: &StepContext<'_>) -> Self { Self(cx.owner) }
    fn matches(self, cx: &StepContext<'_>) -> bool { self.0 == cx.owner }
}
type NativeAllocationIdentity = u64;
pub struct StepContext<'a> {
    owner: u64,
    receiver: Option<(NativeAllocationIdentity, u64)>,
    bytes: usize,
    fuel: usize,
    builds: &'a mut usize,
    quote: Option<RetirementDemand>,
}
impl StepContext<'_> {
    fn native_receiving_identity(&self) -> Option<(NativeAllocationIdentity, u64)> { self.receiver }
}
pub struct OriginalConstructionAdmission;
#[derive(PartialEq, Debug)]
pub enum DslValue { Object(Vec<(String, DslValue)>), String(String) }
pub mod kernel {
    use super::*;
    pub struct InvocationResult {
        pub output: DslValue, pub mutations: Vec<()>, pub inverse_group: UndoGroup,
        pub diagnostics: Vec<()>, pub requested_effects: Vec<()>, pub events: Vec<()>,
        pub ui_scope: UiDirtyScope, pub history_patch: Option<()>,
    }
    pub struct InvocationId(pub String);
    pub enum UiDirtyScope { None }
    pub struct UndoGroup { pub invocation_id: InvocationId, pub mutations: Vec<()>, pub inverse_mutations: Vec<()>, pub member_edits: Vec<()> }
}
pub struct RetainedWorkOutcome<T> { result: Result<(T, RetirementDemand), OriginalTurnFailure>, work: usize }
fn original(demand: RetirementDemand) -> RetirementDemand { demand }
fn progress(demand: RetirementDemand) -> RetirementDemand { demand }
pub fn admit_original_construction_resumable<T>(
    cx: &mut StepContext<'_>, _: &mut OriginalConstructionAdmission, output: &mut Option<T>,
    demand: RetirementDemand, work: usize, build: impl FnOnce((), ()) -> RetainedWorkOutcome<T>,
) -> Result<bool, OriginalTurnFailure> {
    cx.quote=Some(demand);
    if cx.bytes < demand.capacity_bytes || cx.fuel < work { return Ok(false); }
    let built=build((), ());
    assert_eq!(built.work, work);
    let (result, observed)=built.result?;
    assert_eq!(observed.capacity_bytes,demand.capacity_bytes);
    *output=Some(result);
    *cx.builds+=1;
    Ok(true)
}
'''

tests = r'''
fn test_context(builds: &mut usize) -> StepContext<'_> {
    StepContext { owner: 10, receiver: Some((20,30)), bytes: usize::MAX, fuel: 1, builds, quote: None }
}
fn fields(result: &kernel::InvocationResult) -> Vec<(&str,&str)> {
    let DslValue::Object(entries)=&result.output else { panic!("wrong receipt value") };
    entries.iter().map(|(key,value)| {
        let DslValue::String(value)=value else { panic!("wrong receipt field") };
        (key.as_str(),value.as_str())
    }).collect()
}
#[test]
fn old_and_registered_query_receipts_keep_distinct_shapes() {
    let mut builds=0;
    let mut cx=test_context(&mut builds);
    let operation=Operation{operation:Word(u64::MAX),generation:Word(0)};
    let mut ordinary=None;
    let mut query=None;
    let mut admission=OriginalConstructionAdmission;
    assert!(admit_original_emission_receipt(operation,&mut cx,&mut admission,&mut ordinary).unwrap());
    let ordinary_quote=cx.quote.unwrap();
    let stamp=OriginalEmissionReceipt::capture_registered(operation,true,&cx).unwrap();
    assert!(stamp.admit(&mut cx,&mut admission,&mut query).unwrap());
    let query_quote=cx.quote.unwrap();
    let ordinary=ordinary.unwrap();
    let query=query.unwrap();
    assert_eq!(fields(&ordinary),vec![("operationId","18446744073709551615"),("generation","0")]);
    assert_eq!(fields(&query),vec![("generation","0"),("kind","typed-operation-accepted-v1"),("operationId","18446744073709551615")]);
    assert_eq!(query.inverse_group.invocation_id.0,ordinary.inverse_group.invocation_id.0);
    assert_eq!(query_quote.capacity_bytes-ordinary_quote.capacity_bytes,size_of::<(String,DslValue)>()+"kindtyped-operation-accepted-v1".len());
    assert_eq!(query_quote.copy_bytes-ordinary_quote.copy_bytes,query_quote.capacity_bytes-ordinary_quote.capacity_bytes);
    assert!(query.mutations.is_empty() && query.events.is_empty());
    assert_eq!(query_quote.depth,1);
    assert_eq!(query_quote.release_bytes,0);
}
#[test]
fn receipt_denies_foreign_owner_recipient_and_insufficient_funding() {
    let mut builds=0;
    let mut cx=test_context(&mut builds);
    let operation=Operation{operation:Word(192),generation:Word(17)};
    let stamp=OriginalEmissionReceipt::capture_registered(operation,true,&cx).unwrap();
    let mut output=None;
    let mut admission=OriginalConstructionAdmission;
    cx.owner=11;
    assert!(stamp.admit(&mut cx,&mut admission,&mut output).is_err());
    cx.owner=10;
    cx.receiver=Some((20,31));
    assert!(stamp.admit(&mut cx,&mut admission,&mut output).is_err());
    cx.receiver=Some((20,30));
    cx.bytes=0;
    assert!(!stamp.admit(&mut cx,&mut admission,&mut output).unwrap());
    let exact=cx.quote.unwrap().capacity_bytes;
    cx.bytes=exact-1;
    assert!(!stamp.admit(&mut cx,&mut admission,&mut output).unwrap());
    cx.bytes=exact;
    cx.fuel=0;
    assert!(!stamp.admit(&mut cx,&mut admission,&mut output).unwrap());
    assert!(output.is_none());
    assert_eq!(*cx.builds,0);
    cx.fuel=1;
    assert!(stamp.admit(&mut cx,&mut admission,&mut output).unwrap());
    assert_eq!(*cx.builds,1);
}
#[test]
fn query_lane_is_exclusive() {
    use ArtifactToolPublicationLane::*;
    assert!(QueryResult.is_exclusive()&&HostOnly.is_exclusive());
    assert!(!Artifact.is_exclusive()&&!Interaction.is_exclusive());
}
'''

out = Path(sys.argv[1])
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(prefix + lane + body + tests)
print(out)
