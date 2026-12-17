use super::*;
mod effect;
use semio_s_artifact_stdio_contract_wire::snapshot_edit_source;

#[test]
fn retained_copy_original_backing_uses_shared_four_axis_allocator_law(){
 use semio_framework_value::retained_clone::RetainedCloneGrant;
 use semio_framework_trace::observe_heap_allocations_on_this_thread;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../♻️close/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let capacity=row["capacity"].as_u64().unwrap()as usize;let mut bytes=Vec::with_capacity(capacity);bytes.extend_from_slice(row["content"].as_str().unwrap().as_bytes());let actual=bytes.capacity();
  let mut reserved=row["reserved"].as_bool().unwrap();let mut complete=row["complete"].as_bool().unwrap();let demand=retained_copy_close_demands(&bytes,reserved,complete);let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};assert_eq!(demand.release_bytes,actual);
  if demand.depth!=0{for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{let(step,heap)=observe_heap_allocations_on_this_thread(||retained_copy_close_step(&mut bytes,&mut reserved,&mut complete,denied));assert_eq!(heap,Default::default());assert!(matches!(step,semio_framework_job::InteractiveJobCloseStep::Pending{progress}if progress==Default::default()));}}
  if actual>0{let(step,heap)=observe_heap_allocations_on_this_thread(||retained_copy_close_step(&mut bytes,&mut reserved,&mut complete,RetainedCloneGrant{maximum_release_bytes:actual-1,..grant}));assert_eq!(heap,Default::default());assert!(matches!(step,semio_framework_job::InteractiveJobCloseStep::Pending{progress}if progress==Default::default()));let(step,heap)=observe_heap_allocations_on_this_thread(||retained_copy_close_step(&mut bytes,&mut reserved,&mut complete,grant));assert_eq!(heap.requested_bytes,0);assert_eq!(heap.released_bytes,actual);assert!(matches!(step,semio_framework_job::InteractiveJobCloseStep::Pending{progress}if progress.released_bytes==actual&&progress.retained_capacity_bytes==0));}
  for _ in 0..2{let(step,heap)=observe_heap_allocations_on_this_thread(||retained_copy_close_step(&mut bytes,&mut reserved,&mut complete,RetainedCloneGrant{maximum_release_bytes:0,maximum_depth:1,..grant}));assert_eq!(heap,Default::default());if matches!(step,semio_framework_job::InteractiveJobCloseStep::Complete{..}){break;}}
  assert!(bytes.is_empty()&&bytes.capacity()==0&&!reserved&&!complete);
 }
}

use semio_plugin::plugin_app_close_prelude::store as fixture_store;
use std::collections::BTreeMap;

fn apply_snapshot_edit<S: ArtifactDsl + ToValue + FromValue>(snapshot: &S, event: &SnapshotEditEvent) -> Result<S, SnapshotEditError> {
    if let SnapshotEditEvent::ReplaceSource { source } = event {
        return snapshot_from_edit_source(source);
    }
    let mut value = snapshot.to_value();
    match event {
        SnapshotEditEvent::SetValue { path, value: next } => set_value(&mut value, path, next.clone())?,
        SnapshotEditEvent::InsertValue { path, value: next } => insert_value(&mut value, path, next.clone())?,
        SnapshotEditEvent::RemoveValue { path } => {
            remove_value(&mut value, path)?;
        }
        SnapshotEditEvent::MoveValue { from, path } => move_value(&mut value, from, path)?,
        SnapshotEditEvent::RenameKey { path, key } => rename_key(&mut value, path, key)?,
        SnapshotEditEvent::ReplaceSource { .. } => unreachable!(),
    }
    validate_value(&value, "")?;
    let next = S::from_value(value.clone()).map_err(|error| SnapshotEditError::new("stdio.snapshot-edit.schema-invalid", "", error.to_string()))?;
    if !values_equivalent(&next.to_value(), &value) {
        return Err(SnapshotEditError::new("stdio.snapshot-edit.lossy-conversion", "", "the typed snapshot would normalize or discard part of the edit"));
    }
    Ok(next)
}

fn apply_snapshot_edit_with_schema<S: ArtifactDsl + ToValue + FromValue>(snapshot: &S, event: &SnapshotEditEvent, schema: &str) -> Result<S, SnapshotEditError> {
    let next = apply_snapshot_edit(snapshot, event)?;
    validate_snapshot_value_against_schema(&next.to_value(), schema)?;
    Ok(next)
}

#[derive(Clone, Debug, PartialEq)]
struct NativeCommand(u8);

impl kernel::OpBinary for NativeCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = &["native"];
    fn encode_op(&self) -> Result<Vec<u8>, kernel::ProtocolError> {
        Ok(vec![self.0])
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, kernel::ProtocolError> {
        bytes.first().copied().map(Self).ok_or_else(|| kernel::ProtocolError::Malformed { what: "native fixture", offset: 0, detail: "empty".into() })
    }
}

crate::snapshot_editing_command_roster!(NativeCommand, ["native"]);

struct RawNativeCommand(String);

impl kernel::OpBinary for RawNativeCommand {
    fn encode_op(&self) -> Result<Vec<u8>, kernel::ProtocolError> {
        Ok(self.0.as_bytes().to_vec())
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, kernel::ProtocolError> {
        String::from_utf8(bytes.to_vec()).map(Self).map_err(|error| kernel::ProtocolError::Malformed { what: "raw native fixture", offset: 0, detail: error.to_string() })
    }
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(deny_unknown_fields)]
struct FixtureSnapshot {
    schema: String,
    title: String,
    active: bool,
    count: u64,
    ratio: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    optional: Option<String>,
    choice: FixtureChoice,
    labels: BTreeMap<String, String>,
    items: Vec<FixtureItem>,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum FixtureChoice {
    First { level: u64 },
    Second { name: String },
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(deny_unknown_fields)]
struct FixtureItem {
    id: String,
    enabled: bool,
}

impl ArtifactDsl for FixtureSnapshot {
    const EXTENSION: &'static str = "json";

    fn parse_dsl(text: &str) -> Result<Self, kernel::TextError> {
        Err(kernel::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("native source omits details: {text}"), kernel::TextSpan::at(1, 1)))
    }

    fn print_dsl(&self) -> String {
        self.title.clone()
    }
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🪆️snapshot-edits/🔣️patch-cases.json")).expect("language-neutral snapshot edit fixture")
}

fn snapshot(value: &serde_json::Value) -> FixtureSnapshot {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("typed fixture snapshot")
}

fn event(value: &serde_json::Value) -> SnapshotEditEvent {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("typed fixture event")
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct ProbePreparationFactory {
    accepts: fn(&u8) -> bool,
    retained_bytes: usize,
}

impl fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<u8, u8> for ProbePreparationFactory {
    fn preflight(&self, mutation: &u8, _lane: fixture_store::os_store::store_schema::HistoryLane) -> Result<fixture_store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
        if (self.accepts)(mutation) {
            Ok(fixture_store::os_store::one_item::ArtifactStoreOneItemFootprint { work_items: fixture_store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS, retained_bytes: self.retained_bytes })
        } else {
            Err("probe-refused".into())
        }
    }

    fn begin_batch_digest(&self,_edit:&mut Option<Box<fixture_store::Edit<u8>>>,_grant:semio_framework_value::retained_clone::RetainedCloneGrant)->Result<Option<(Box<dyn fixture_store::ArtifactStoreBatchDigest<u8>>,semio_framework_value::retained_clone::RetainedCloneProgress)>,semio_framework_value::ValueError>{
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"preflight-only fixture has no batch digest owner"))
    }
    fn begin_demand(&self,_mutation:&u8,_lane:fixture_store::os_store::store_schema::HistoryLane)->Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand,semio_framework_value::ValueError>{
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"preflight-only fixture has no preparation owner"))
    }
    fn begin_copy_byte_demand(&self,_mutation:&u8,_lane:fixture_store::os_store::store_schema::HistoryLane)->Result<usize,semio_framework_value::ValueError>{
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"preflight-only fixture has no preparation owner"))
    }
    fn begin(&self, request:fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<u8,u8,u8>,_grant:fixture_store::os_store::one_item::ArtifactStoreOneItemGrant)->Result<(Box<dyn fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<u8,u8>>,semio_framework_value::retained_clone::RetainedCloneProgress),(semio_framework_value::ValueError,fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<u8,u8,u8>)>{
        Err((semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"preflight-only fixture has no preparation owner"),request))
    }
}

struct ProbePreparation {
    remaining: usize,
    last_work: u64,
    checkpoint: fixture_store::os_store::one_item::ArtifactStoreOneItemCheckpoint,
    cancelled: bool,
    closing: bool,
}

impl fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<u8, u8> for ProbePreparation {
    fn last_turn_work(&self)->u64{self.last_work}
    fn advance(&mut self, _body: usize, grant: fixture_store::os_store::one_item::ArtifactStoreOneItemGrant, _receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<fixture_store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::OriginalReceivingPrimary> {
        self.last_work=0;
        if !grant.permits_one() || self.cancelled || self.closing || self.remaining == 0 {
            return Ok(fixture_store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
        }
        self.last_work=1;
        self.remaining -= 1;
        self.checkpoint.cursor += 1;
        self.checkpoint.completed_items += 1;
        self.checkpoint.completed_bytes += 1;
        Ok(fixture_store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Progress(self.checkpoint, Default::default()))
    }

    fn checkpoint(&self) -> fixture_store::os_store::one_item::ArtifactStoreOneItemCheckpoint {
        self.checkpoint
    }

    fn prepared(&self) -> Option<&fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<u8, u8>> {
        None
    }

    fn take_prepared(&mut self) -> Option<fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<u8, u8>> {
        None
    }

    fn cancel(&mut self) {
        self.cancelled = true;
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn has_pending_receiving_recovery(&self)->bool{false}
    fn pending_receiving_demand(&self)->Option<semio_framework_value::RetirementDemand>{None}
    fn pending_receiving_recovery(&mut self)->Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>>{None}
    fn finish_receiving_recovery(&mut self,_body: usize, _control:&mut semio_framework_value::native_decoding::NativeRetirementDecodeControl<'_, '_>)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{semio_framework_value::RetainedWorkOutcome{result:Ok(Default::default()),work:0}}
    fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
        use semio_framework_value::retained_clone::{RetainedCloneStep,RetainedCloneProgress};
        let grant=effect.grant();
        let step=if self.closing&&self.remaining==0{RetainedCloneStep::Complete(Default::default())}
        else if !self.closing||grant.maximum_items<1||grant.maximum_copy_bytes<std::mem::size_of::<usize>(){RetainedCloneStep::Progress(Default::default())}
        else{self.remaining-=1;RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<usize>(),..Default::default()})};
        semio_framework_value::RetirementPollExit::settle(effect,Ok(step))
    }
    fn next_close_copy_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(if self.remaining==0{0}else{std::mem::size_of::<usize>()})}
    fn next_close_capacity_byte_demand(&self,_copy:usize)->Result<usize,semio_framework_value::ValueError>{Ok(0)}
    fn next_close_release_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(0)}
    fn next_close_depth_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(usize::from(self.remaining!=0))}

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.remaining == 0
    }
}

#[test]
fn retained_native_route_refuses_without_fallback_and_lifecycle_is_cancelable() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧵️retained-native/🔣️.json")).expect("retained native fixture");
    let primary: ArtifactPreparationFactory<u8, u8> = std::sync::Arc::new(ProbePreparationFactory { accepts: |mutation| *mutation == 1, retained_bytes: 11 });
    let fallback: ArtifactPreparationFactory<u8, u8> = std::sync::Arc::new(ProbePreparationFactory { accepts: |_| true, retained_bytes: 22 });
    let factory: ArtifactPreparationFactory<u8, u8> = routed_native_edit_preparation_factory(Some(NativeEditPreparationRoute::new(|mutation| *mutation == 1 || *mutation == 2, primary)), fallback);
    for row in fixture["routeCases"].as_array().expect("route cases") {
        let mutation = row["mutation"].as_u64().expect("mutation") as u8;
        let actual = factory.preflight(&mutation, fixture_store::os_store::store_schema::HistoryLane::Document);
        match row["expected"].as_str().expect("expected route") {
            "primary" => assert_eq!(actual.expect("primary route").retained_bytes, 11, "{}", row["id"]),
            "fallback" => assert_eq!(actual.expect("fallback route").retained_bytes, 22, "{}", row["id"]),
            "refused" => assert_eq!(actual.expect_err("recognized refusal must not fall back"), "probe-refused", "{}", row["id"]),
            other => panic!("unknown route expectation {other}"),
        }
    }

    let lifecycle = &fixture["lifecycle"];
    let units = lifecycle["units"].as_u64().expect("units") as usize;
    let cancel_after = lifecycle["cancelAfter"].as_u64().expect("cancel after") as usize;
    let mut preparation = ProbePreparation { remaining: units, last_work:0, checkpoint: Default::default(), cancelled: false, closing: false };
    let grant = fixture_store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items:1,maximum_copy_bytes:std::mem::size_of::<usize>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1 };
    let mut receiving = semio_os_store_testing_prelude::FixtureStoreReceiving::new(semio_framework_value::testing::physical_test_close_grant());
    let mut progress = Vec::new();
    for _ in 0..cancel_after {
        let fixture_store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Progress(checkpoint, physical) = receiving.receive(|control| fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation::advance(&mut preparation, 0, grant, control)).expect("progress") else {
            panic!("retained preparation did not progress");
        };
        assert_eq!(physical.copied_items,0);
        assert_eq!(fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation::last_turn_work(&preparation),1);
        let denied=fixture_store::os_store::one_item::ArtifactStoreOneItemGrant{maximum_items:0,..grant};
        assert_eq!(receiving.receive(|control|fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation::advance(&mut preparation,0,denied,control)).unwrap(),fixture_store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
        assert_eq!(fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation::last_turn_work(&preparation),0);
        progress.push(checkpoint.cursor as u64);
    }
    assert_eq!(progress, lifecycle["expectedProgress"].as_array().expect("progress").iter().map(|value| value.as_u64().expect("cursor")).collect::<Vec<_>>());
    fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation::cancel(&mut preparation);
    assert_eq!(receiving.receive(|control| fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation::advance(&mut preparation, 0, grant, control)).expect("cancel blocks"), fixture_store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
    fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation::begin_close(&mut preparation);
    let mut close_steps = 0usize;
    loop {
        close_steps += 1;
        if matches!(effect::settled(effect::with_effect(grant.retained_grant(),1<<40,&mut None,|effect|fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation::close_step(&mut preparation,effect))).result.expect("bounded close"),semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) {
            break;
        }
    }
    assert_eq!(close_steps, lifecycle["expectedCloseSteps"].as_u64().expect("close steps") as usize);
    assert!(fixture_store::os_store::one_item_publication::ArtifactStoreOneItemPreparation::terminal_is_empty(&preparation));

    let text_copy = &fixture["textCopy"];
    let byte_length = text_copy["byteLength"].as_u64().expect("text byte length") as usize;
    let page_bytes = text_copy["pageBytes"].as_u64().expect("text page bytes") as usize;
    let source = "x".repeat(byte_length);
    let mut copy = RetainedTextCopy::default();
    assert_eq!(copy.advance(&source, page_bytes).expect("reserve text owner"), Some(0));
    let mut data_steps = 0usize;
    while !copy.is_complete() {
        copy.advance(&source, page_bytes).expect("copy one text page");
        data_steps += 1;
    }
    assert_eq!(data_steps, text_copy["expectedDataSteps"].as_u64().expect("data steps") as usize);
    assert_eq!(copy.take().expect("completed text owner"), source);

    let unicode = text_copy["interruptedUnicode"].as_str().expect("unicode interruption source");
    for stop in text_copy["partialByteStops"].as_array().expect("partial byte stops").iter().map(|value| value.as_u64().expect("partial byte stop") as usize) {
        let mut interrupted = RetainedTextCopy::default();
        assert_eq!(interrupted.advance(unicode, stop).expect("reserve interrupted text"), Some(0));
        assert_eq!(interrupted.advance(unicode, stop).expect("copy interrupted bytes"), Some(stop));
        let partial = interrupted.take_partial_bytes();
        assert_eq!(partial, unicode.as_bytes()[..stop]);
        assert_eq!(String::from_utf8(partial).is_ok(), unicode.is_char_boundary(stop));
    }

    let command_admission = &fixture["commandAdmission"];
    let maximum_bytes = command_admission["maximumBytes"].as_u64().expect("maximum command bytes") as usize;
    for row in command_admission["cases"].as_array().expect("command admission cases") {
        let value = row["value"].as_str().expect("command value");
        let result = admit_bounded_native_command(&RawNativeCommand(value.into()), maximum_bytes);
        assert_eq!(result.is_ok(), row["accepted"].as_bool().expect("admission result"), "{}", row["id"]);
    }

    let mut cancelled = RetainedTextCopy::default();
    cancelled.advance(&source, page_bytes).expect("reserve cancelled owner");
    let cancel_after = text_copy["cancelAfterBytes"].as_u64().expect("cancel bytes") as usize;
    let mut copied = 0usize;
    while copied < cancel_after {
        copied += cancelled.advance(&source, page_bytes).expect("copy cancelled text").expect("positive byte grant");
    }
    assert_eq!(copied, cancel_after);
    let mut close_steps = 0usize;
    while !cancelled.terminal_is_empty() {
        close_steps += 1;
        let demand=cancelled.close_demands();cancelled.close_step(semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth});
    }
    assert_eq!(close_steps,2);

    let document_copy = &fixture["documentCopy"];
    let sibling_length = document_copy["siblingByteLength"].as_u64().expect("sibling byte length") as usize;
    let page_bytes = document_copy["pageBytes"].as_u64().expect("document page bytes") as usize;
    let sibling: Vec<u8> = (0..sibling_length).map(|index| (index % 251) as u8).collect();
    let mut copy = RetainedBytesCopy::default();
    assert_eq!(copy.advance(&sibling, page_bytes).expect("reserve byte owner"), Some(0));
    let mut data_steps = 0usize;
    while !copy.is_complete() {
        assert!(copy.advance(&sibling, page_bytes).expect("copy one byte page").expect("positive byte grant") <= page_bytes);
        data_steps += 1;
    }
    assert!(data_steps > document_copy["minimumCompleteTurns"].as_u64().expect("minimum complete turns") as usize);
    assert_eq!(copy.take().expect("completed byte owner"), sibling);

    let mut cancelled = RetainedBytesCopy::default();
    cancelled.advance(&sibling, page_bytes).expect("reserve cancelled byte owner");
    for _ in 0..document_copy["cancelAfterTurns"].as_u64().expect("cancel after turns") {
        assert!(cancelled.advance(&sibling, page_bytes).expect("copy cancelled byte page").expect("positive byte grant") <= page_bytes);
    }
    while !cancelled.terminal_is_empty() {
        let demand=cancelled.close_demands();cancelled.close_step(semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth});
    }
}

#[test]
fn accepted_edits_match_json_patch_oracle() {
    let fixture = fixture();
    let base = snapshot(&fixture["base"]);
    for case in fixture["accepted"].as_array().expect("accepted cases") {
        let mut oracle = fixture["base"].clone();
        let patch: json_patch::Patch = serde_json::from_value(case["patch"].clone()).expect("JSON Patch oracle input");
        json_patch::patch(&mut oracle, &patch).expect("JSON Patch oracle accepts case");
        let actual = apply_snapshot_edit(&base, &event(&case["event"])).unwrap_or_else(|error| panic!("{}: {error:?}", case["id"]));
        assert_eq!(serde_json::Value::from(actual.to_value()), oracle, "{}", case["id"]);
    }
}

#[test]
fn rejected_edits_preserve_the_typed_document() {
    let fixture = fixture();
    let base = snapshot(&fixture["base"]);
    let before = base.to_value();
    for case in fixture["rejected"].as_array().expect("rejected cases") {
        let error = apply_snapshot_edit(&base, &event(&case["event"])).expect_err(case["id"].as_str().expect("case id"));
        assert_eq!(error.code, case["code"].as_str().expect("error code"), "{}", case["id"]);
        assert_eq!(base.to_value(), before, "{}", case["id"]);
    }
}

#[test]
fn ambiguous_and_non_finite_values_are_rejected_without_mutation() {
    let fixture = fixture();
    let base = snapshot(&fixture["base"]);
    let duplicate = SnapshotEditEvent::SetValue { path: "/labels".into(), value: DslValue::Object(vec![("same".into(), DslValue::String("a".into())), ("same".into(), DslValue::String("b".into()))]) };
    assert_eq!(apply_snapshot_edit(&base, &duplicate).expect_err("duplicate key").code, "stdio.snapshot-edit.ambiguous-object");
    let non_finite = SnapshotEditEvent::SetValue { path: "/ratio".into(), value: DslValue::float(f64::INFINITY) };
    assert_eq!(apply_snapshot_edit(&base, &non_finite).expect_err("non-finite number").code, "stdio.snapshot-edit.non-finite-number");
}

#[test]
fn schema_constraints_reject_an_addressed_value_atomically() {
    let fixture = fixture();
    let base = snapshot(&fixture["base"]);
    let cases = &fixture["constraintCases"];
    let schema = cases["input"]["schema"].to_string();
    let accepted = apply_snapshot_edit_with_schema(&base, &event(&cases["accepted"]), &schema).expect("boundary value");
    assert_eq!(accepted.count, 4);
    let error = apply_snapshot_edit_with_schema(&base, &event(&cases["rejected"]), &schema).expect_err("maximum");
    assert_eq!(error.code, cases["errorCode"].as_str().expect("error code"));
    assert_eq!(error.path, cases["errorPath"].as_str().expect("error path"));
    assert!(error.message.contains("maximum"));
    assert_eq!(base.count, 2);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&snapshot_edit_source(&base)).expect("third-party JSON oracle")["count"], 2);
}

#[test]
fn integral_json_numbers_edit_float_fields_without_losing_precision() {
    let fixture = fixture();
    let base = snapshot(&fixture["base"]);
    for row in fixture["floatInputs"].as_array().expect("numeric control cases") {
        let source = row["source"].as_str().unwrap();
        let value: DslValue = semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let result = apply_snapshot_edit(&base, &SnapshotEditEvent::SetValue { path: "/ratio".into(), value });
        if row["accepted"].as_bool().unwrap() {
            let oracle: f64 = serde_json::from_str(source).unwrap();
            assert_eq!(result.unwrap_or_else(|error| panic!("{source}: {error}")).ratio, oracle);
        } else {
            assert_eq!(result.expect_err("rounded integer must not reach a float field").code, "stdio.snapshot-edit.lossy-conversion");
        }
    }
}

#[test]
fn action_json_and_operation_codecs_preserve_typed_values() {
    let args = DslValue::object([("path".to_string(), DslValue::String("/choice".into())), ("value".to_string(), DslValue::String(r#"{"kind":"second","name":"chosen"}"#.into())), ("valueEncoding".to_string(), DslValue::String("json".into()))]);
    let parsed = snapshot_edit_event_from_action(SET_SNAPSHOT_VALUE_ACTION_ID, Some(&args)).expect("valid action").expect("known action");
    let text = <SnapshotEditEvent as kernel::OpText>::print_op(&parsed);
    assert_eq!(<SnapshotEditEvent as kernel::OpText>::parse_op(&text).expect("text round trip"), parsed);
    let bytes = <SnapshotEditEvent as kernel::OpBinary>::encode_op(&parsed).expect("binary encode");
    assert_eq!(<SnapshotEditEvent as kernel::OpBinary>::decode_op(&bytes).expect("binary round trip"), parsed);
    let source_args = DslValue::object([("value".to_string(), DslValue::String("invalid local draft".into()))]);
    assert_eq!(snapshot_edit_event_from_action(REPLACE_SNAPSHOT_SOURCE_ACTION_ID, Some(&source_args)).expect("source input").expect("known source action"), SnapshotEditEvent::ReplaceSource { source: "invalid local draft".into() });
    let encoded_args = DslValue::object([("path".to_string(), DslValue::String("/choice".into())), ("value".to_string(), DslValue::String(r#"{"kind":"first","level":7}"#.into())), ("valueEncoding".to_string(), DslValue::String("json".into()))]);
    assert!(matches!(snapshot_edit_event_from_action(SET_SNAPSHOT_VALUE_ACTION_ID, Some(&encoded_args)).expect("encoded control").expect("known action"), SnapshotEditEvent::SetValue { value: DslValue::Object(_), .. }));
    let rename_args = DslValue::object([("path".to_string(), DslValue::String("/labels/z".into())), ("value".to_string(), DslValue::String("renamed".into()))]);
    assert_eq!(snapshot_edit_event_from_action(RENAME_SNAPSHOT_KEY_ACTION_ID, Some(&rename_args)).expect("rename input").expect("known rename action"), SnapshotEditEvent::RenameKey { path: "/labels/z".into(), key: "renamed".into() });
}

#[test]
fn chunked_rfc6901_paths_join_losslessly_and_require_one_canonical_shape() {
    let segment = "é/🚀~field".repeat(96);
    let pointer = format!("/{}", segment.replace('~', "~0").replace('/', "~1"));
    let split = pointer.char_indices().nth(240).map(|(index, _)| index).expect("UTF-8 split boundary");
    let args = DslValue::object([("pathChunks".to_string(), DslValue::Array(vec![DslValue::String(pointer[..split].into()), DslValue::String(pointer[split..].into())])), ("value".to_string(), DslValue::String("updated".into()))]);
    assert_eq!(snapshot_edit_event_from_action(SET_SNAPSHOT_VALUE_ACTION_ID, Some(&args)).expect("chunked path").expect("known action"), SnapshotEditEvent::SetValue { path: pointer.clone(), value: DslValue::String("updated".into()) });
    let ambiguous = DslValue::object([("path".to_string(), DslValue::String(pointer)), ("pathChunks".to_string(), DslValue::Array(vec![DslValue::String("/other".into())])), ("value".to_string(), DslValue::String("updated".into()))]);
    assert_eq!(snapshot_edit_event_from_action(SET_SNAPSHOT_VALUE_ACTION_ID, Some(&ambiguous)).expect_err("two pointer shapes").code.0, "stdio.snapshot-edit.path-shape");
    let definition = snapshot_edit_commands().into_iter().find(|definition| definition.id == SET_SNAPSHOT_VALUE_ACTION_ID).expect("set action");
    assert!(definition.args.iter().any(|argument| argument.id == "pathChunks" && matches!(argument.schema, semio_plugin::ArgSchema::Array { .. })));
}

/// 🏷️ A typed XML name that is empty, spaced or markup-bearing is refused with its own localized code.
#[test]
fn typed_xml_names_reject_empty_spaced_and_markup_names() {
    let fixture = fixture();
    for encoding in ["xml-element-name", "xml-attribute-name"] {
        for name in fixture["namedInsertRejections"].as_array().expect("rejected names") {
            let args = DslValue::object([("path".to_string(), DslValue::String("/items/-".into())), ("value".to_string(), DslValue::String(name.as_str().expect("name").into())), ("valueEncoding".to_string(), DslValue::String(encoding.into()))]);
            assert_eq!(snapshot_edit_event_from_action(INSERT_SNAPSHOT_VALUE_ACTION_ID, Some(&args)).expect_err("rejected name").code.0, "stdio.snapshot-edit.invalid-name", "{encoding} {name}");
        }
    }
    assert!(snapshot_edit_fault_notices().iter().any(|(code, _)| *code == "stdio.snapshot-edit.invalid-name"));
}

/// 🙈️ Raw-XML path and whole-source commands stay out of the palette while remaining declared for agents, tools and the Details and Source windows.
#[test]
fn raw_snapshot_edit_commands_are_hidden_from_the_palette() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪆️snapshot-edits/🔣️palette-visibility.json")).expect("language-neutral palette visibility fixture");
    let hidden: Vec<&str> = fixture["hiddenFromPalette"].as_array().expect("hidden ids").iter().map(|id| id.as_str().expect("id")).collect();
    let definitions = snapshot_edit_commands();
    let mut declared: Vec<&str> = definitions.iter().map(|definition| definition.id.as_str()).collect();
    declared.sort_unstable();
    let mut expected = hidden.clone();
    expected.sort_unstable();
    assert_eq!(declared, expected);
    assert!(definitions.iter().all(|definition| !definition.in_palette));
}

#[test]
fn direct_control_action_inputs_preserve_their_typed_values() {
    let fixture = fixture();
    let definitions = snapshot_edit_commands();
    for case in fixture["actionInputs"].as_array().expect("direct action inputs") {
        let args: DslValue = semio_framework_pack_json::from_json_str(&case["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("typed action args");
        let definition = definitions.iter().find(|definition| definition.id == case["action"].as_str().expect("action id")).expect("registered action");
        let effective = semio_plugin::effective_action_args(&definition.args, &args, None);
        assert!(semio_plugin::missing_required_args(&definition.args, &effective).is_empty(), "{}: host action argument admission", case["id"]);
        let actual = snapshot_edit_event_from_action(case["action"].as_str().expect("action id"), Some(&effective)).unwrap_or_else(|error| panic!("{}: {error:?}", case["id"])).expect("known action");
        let actual = event(&serde_json::from_str(&snapshot_edit_source(&actual)).expect("event JSON"));
        assert_eq!(actual, event(&case["expectedEvent"]), "{}", case["id"]);
    }
}

#[test]
fn source_replacement_validates_the_complete_snapshot_without_defaulting() {
    let fixture = fixture();
    let base = snapshot(&fixture["base"]);
    let mut source = fixture["base"].clone();
    source["title"] = serde_json::Value::String("Source".into());
    let next = apply_snapshot_edit(&base, &SnapshotEditEvent::ReplaceSource { source: source.to_string() }).expect("valid source");
    assert_eq!(next.title, "Source");
    let error = apply_snapshot_edit(&base, &SnapshotEditEvent::ReplaceSource { source: "not json".into() }).expect_err("invalid source");
    assert_eq!(error.code, "stdio.snapshot-edit.invalid-source");
    assert_eq!(base.title, "Alpha");
}

#[test]
fn malformed_source_is_admitted_by_bounded_preflight_then_reports_its_exact_typed_span() {
    let diagnostic_fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🩺️source-diagnostic/🔣️.json")).expect("source diagnostic fixture");
    let edit_fixture = fixture();
    let base = snapshot(&edit_fixture["base"]);
    for row in diagnostic_fixture["cases"].as_array().expect("diagnostic cases") {
        let source = row["source"].as_str().expect("source");
        let event = SnapshotEditEvent::ReplaceSource { source: source.to_owned() };
        assert!(snapshot_edit_value_is_admitted(&event, &base), "{}: bounded preflight admits semantic validation", row["id"]);
        let oracle = serde_json::from_str::<serde_json::Value>(source).expect_err("the independent JSON parser rejects malformed source");
        let error = apply_snapshot_edit(&base, &event).expect_err("the reducer rejects malformed source");
        let expected = &row["expected"];
        let span = error.span.expect("malformed source has a span");
        assert_eq!(error.code, expected["code"].as_str().expect("code"), "{}", row["id"]);
        assert_eq!((u64::from(span.line), u64::from(span.column), u64::from(span.length)), (expected["line"].as_u64().unwrap(), expected["column"].as_u64().unwrap(), expected["length"].as_u64().unwrap()), "{}", row["id"]);
        assert_eq!((oracle.line() as u64, oracle.column() as u64), (u64::from(span.line), u64::from(span.column)), "{}: serde_json independently locates the same refusal", row["id"]);
        let fault = snapshot_edit_fault(error);
        assert_eq!(fault.code.0, "stdio.snapshot-edit.invalid-source");
        assert_eq!(fault.span, Some(span));
    }
}

#[test]
fn command_wrapper_frames_native_binary_without_a_native_text_codec() {
    let native = SnapshotEditingCommand::Native(NativeCommand(7));
    let printed = <SnapshotEditingCommand<NativeCommand> as kernel::OpText>::print_op(&native);
    assert_eq!(<SnapshotEditingCommand<NativeCommand> as kernel::OpText>::parse_op(&printed).expect("native text frame"), native);
    let edit = SnapshotEditingCommand::<NativeCommand>::Edit(SnapshotEditEvent::RemoveValue { path: "/optional".into() });
    let bytes = <SnapshotEditingCommand<NativeCommand> as kernel::OpBinary>::encode_op(&edit).expect("edit binary frame");
    assert_eq!(<SnapshotEditingCommand<NativeCommand> as kernel::OpBinary>::decode_op(&bytes).expect("edit binary frame"), edit);
    assert!(<SnapshotEditingCommand<NativeCommand> as kernel::OpBinary>::TOOL_JOB_IDS.contains(&REPLACE_SNAPSHOT_SOURCE_ACTION_ID));
}

#[test]
fn complete_source_preserves_fields_that_native_encoding_cannot_represent() {
    let fixture = fixture();
    let base = snapshot(&fixture["sourceRoundTrip"]);
    let source = snapshot_edit_source(&base);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&source).unwrap(), fixture["sourceRoundTrip"]);
    assert_eq!(snapshot_from_edit_source::<FixtureSnapshot>(&source).unwrap(), base);
    assert_eq!(apply_snapshot_edit(&snapshot(&fixture["base"]), &SnapshotEditEvent::ReplaceSource { source }).unwrap(), base);
    let mut wide_integer = base.clone();
    wide_integer.count = u64::MAX;
    assert_eq!(snapshot_from_edit_source::<FixtureSnapshot>(&snapshot_edit_source(&wide_integer)).unwrap(), wide_integer);
}

#[test]
fn malformed_and_ambiguous_sources_cannot_silently_discard_details() {
    let fixture = fixture();
    let base = snapshot(&fixture["base"]);
    for case in fixture["rejectedSources"].as_array().unwrap() {
        let source = case["source"].as_str().unwrap().to_owned();
        let error = apply_snapshot_edit(&base, &SnapshotEditEvent::ReplaceSource { source }).unwrap_err();
        assert_eq!(error.code, case["code"].as_str().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn source_preserves_wide_integers_with_an_independent_json_oracle() {
    let fixture = fixture();
    let source = fixture["wideIntegerSource"].as_str().unwrap();
    let parsed: DslValue = snapshot_from_edit_source(source).unwrap();
    let oracle: serde_json::Value = serde_json::from_str(source).unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&snapshot_edit_source(&parsed)).unwrap(), oracle);
}

#[test]
fn an_octet_string_equals_the_json_array_of_its_octets() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🟰️octet-equivalence/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let octets = row["octets"].as_array().unwrap().iter().map(|octet| octet.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let json = serde_json::to_string(&row["json"]).unwrap();
        let spelled: DslValue = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let independent = serde_json::to_value(&octets).unwrap();
        assert_eq!(independent == row["json"], row["equivalent"].as_bool().unwrap(), "{}: independent serde_json oracle", row["name"]);
        assert_eq!(values_equivalent(&DslValue::Bytes(octets.clone()), &spelled), row["equivalent"].as_bool().unwrap(), "{}", row["name"]);
        assert_eq!(values_equivalent(&spelled, &DslValue::Bytes(octets)), row["equivalent"].as_bool().unwrap(), "{} is symmetric", row["name"]);
    }
}

#[test]
fn contextual_snapshot_work_uses_original_control_and_never_completes_failed_emission(){
    use semio_framework_job::{StepContext,StepBudget,OperationId,Generation,root_cancel_token};
    fn now()->Option<u64>{Some(1)}
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🎟️contextual-snapshot-edit.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap(){
        let token=root_cancel_token();if row["cancelled"].as_bool().unwrap(){token.cancel_now();}
        let mut sequence=0;let mut retained=Default::default();let mut cx=StepContext::new(OperationId(712),Generation(3),StepBudget::new(row["fuel"].as_u64().unwrap(),1000,Default::default()),token.clone(),now,&mut sequence,&mut retained);
        let original=(&mut cx as *mut StepContext<'_>) as usize;let mut consumed=false;
        let result=tool_job_factories::snapshot_edit_contextual_once(&mut consumed,&mut cx,|cx|{
            assert_eq!((cx as *mut StepContext<'_>) as usize,original);assert!(cx.original_cancel_token().is_same_node(&token));
            if cx.is_cancelled()||cx.should_yield(){return Err(Fault::from("original context stopped"));}
            cx.consume_fuel(row["consume"].as_u64().unwrap());
            if cx.should_yield(){return Err(Fault::from("original fuel stopped"));}
            Ok(vec![7u8])
        });
        assert_eq!(result.as_ref().map_or(0,Vec::len),row["emitted"].as_u64().unwrap() as usize);assert_eq!(cx.fuel_remaining(),row["remaining"].as_u64().unwrap());assert!(consumed);
        let repeated=tool_job_factories::snapshot_edit_contextual_once(&mut consumed,&mut cx,|_|Ok(vec![9u8]));assert!(repeated.is_err());
    }
}

#[test]
fn an_unaddressable_path_with_an_admitted_payload_is_left_to_the_typed_reducer_refusal(){
 let snapshot=DslValue::Object(vec![("xmlParts".into(),DslValue::Array(vec![DslValue::Object(vec![("path".into(),DslValue::String("a.xml".into()))])]))]);
 for pointer in["/xmlParts/-1/path","/xmlParts/7/path","/missing/0"]{
  let event=SnapshotEditEvent::SetValue{path:pointer.into(),value:DslValue::String("x".into())};
  assert!(snapshot_edit_payload_is_admitted(&event),"{pointer}");
  assert!(!snapshot_edit_path_is_admitted(&event,&snapshot),"{pointer}");
 }
 for(pointer,code)in[("/xmlParts/-1/path","stdio.snapshot-edit.invalid-index"),("/xmlParts/7/path","stdio.snapshot-edit.index-out-of-bounds")]{
  let mut value=snapshot.clone();
  assert_eq!(set_value(&mut value,pointer,DslValue::String("x".into())).expect_err("refused").code,code,"{pointer}");
 }
}

#[derive(Clone, Debug, PartialEq)]
struct Octets(Vec<u8>);

impl ToValue for Octets {
    fn to_value(&self) -> DslValue {
        DslValue::Bytes(self.0.clone())
    }
}

impl FromValue for Octets {
    fn from_value(value: DslValue) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            DslValue::Bytes(bytes) => Ok(Self(bytes)),
            DslValue::String(text) => semio_framework_value::bytes::decode_base64(&text).map(Self).map_err(|error| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error)),
            _ => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected octets")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(deny_unknown_fields)]
struct OctetSnapshot {
    schema: String,
    empty: Octets,
    filled: Octets,
}

#[test]
fn an_octet_string_equals_its_padded_base64_text_against_an_independent_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🟰️octet-equivalence/🔤️base64.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let octets = row["octets"].as_array().unwrap().iter().map(|octet| octet.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let text = DslValue::String(row["text"].as_str().unwrap().to_owned());
        let expected = row["equivalent"].as_bool().unwrap();
        assert_eq!(values_equivalent(&DslValue::Bytes(octets.clone()), &text), expected, "{}", row["name"]);
        assert_eq!(values_equivalent(&text, &DslValue::Bytes(octets)), expected, "{} is symmetric", row["name"]);
    }
}

#[test]
fn an_untouched_source_with_empty_and_filled_octets_applies_without_a_lossy_refusal() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🟰️octet-equivalence/🔤️base64.json")).unwrap();
    let row = &fixture["roundTrip"];
    let octets = row["octets"].as_array().unwrap().iter().map(|octet| octet.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let base = OctetSnapshot { schema: row["schema"].as_str().unwrap().to_owned(), empty: Octets(Vec::new()), filled: Octets(octets) };
    let source = snapshot_edit_source(&base);
    let written: serde_json::Value = serde_json::from_str(&source).unwrap();
    assert_eq!(written["empty"], row["empty"]);
    assert_eq!(written["filled"], row["filled"]);
    assert_eq!(snapshot_from_edit_source::<OctetSnapshot>(&source).unwrap(), base);
}

/// 🧭 Shared snapshot commands describe their effects and flag data removal.
#[test]
fn snapshot_command_metadata_describes_mutations_and_flags_data_loss() {
    let commands = snapshot_edit_commands();
    assert_eq!(commands.len(), SNAPSHOT_EDIT_ACTION_IDS.len());
    for command in commands {
        assert!(command.semantics.description.is_some(), "{}", command.id);
        assert_eq!(command.semantics.effects.destructive, matches!(command.id.as_str(), REMOVE_SNAPSHOT_VALUE_ACTION_ID | REPLACE_SNAPSHOT_SOURCE_ACTION_ID), "{}", command.id);
    }
}
