use super::*;
use std::mem::size_of;
use semio_framework_value::{RetainedCloneGrant,retained_clone::{RetainedCloneStep,RetainedCloneProgress},OriginalRetirementFailure,retirement::{RetireOwned,RetirementCursor,RetirementStep,controlled::ControlledRetirement}};

/// 🚗️ Runs one controlled retirement turn under a real original Work action and returns its step with the heap it was receipted against.
pub(crate) fn stepped<T:RetireOwned>(owner:&mut ControlledRetirement<T>,grant:RetainedCloneGrant)->(RetainedCloneStep,(usize,usize)){
    semio_framework_value_clone_source_testing::drive::warm();
    let(outcome,heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||semio_framework_value_clone_source_testing::drive::drive(grant,WORK,|effect|owner.step(grant.maximum_copy_bytes,effect)));
    (outcome.result.expect("original controlled step"),heap)
}

/// 🪙️ Closes one cursor turn under a real original Work action and returns its step with the heap it was receipted against.
pub(crate) fn closed(grant:RetainedCloneGrant,cursor:&mut dyn RetirementCursor)->(RetirementStep,(usize,usize)){
    let progress=|reply:&Result<RetirementStep,OriginalRetirementFailure>|match reply{Ok(RetirementStep::Progress(progress,_)|RetirementStep::ChildProgress(_,progress,_))=>*progress,Err(failure)=>failure.retained_progress(),_=>RetainedCloneProgress::default()};
    semio_framework_value_clone_source_testing::drive::warm();
    let(turn,heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||semio_framework_value_clone_source_testing::drive::drive_reply::<RetirementStep,OriginalRetirementFailure>(grant,WORK,progress,|effect,reply,recover|if recover{cursor.recover_close_into(grant.maximum_copy_bytes,effect,reply)}else{cursor.close_into(grant.maximum_copy_bytes,effect,reply)}));
    let step=match turn.result{Ok(step)=>step,Err(failure)=>RetirementStep::Failure(failure,turn.work)};
    (step,heap)
}
const WORK:u64=1<<16;

#[test]
fn retained_batch_descriptor_has_no_destructor() {
    assert!(!std::mem::needs_drop::<CommandBatchEntry>());
}

//#region 📥️CommandIngressPages
/// 📥️ The cross-language paged command-ingress contract — the same rows the TypeScript host writer's
/// twin reads (`🎭️actor/📮️shard-client/🧪️tests/📥️command-ingress-pages/🟦️.ts`).
#[derive(serde::Deserialize)]
struct CommandIngressPagesFixture {
    #[serde(rename = "pageBytes")]
    page_bytes: usize,
    #[serde(rename = "commandMaximumBytes")]
    command_maximum_bytes: usize,
    #[serde(rename = "maximumPages")]
    maximum_pages: usize,
    rows: Vec<CommandIngressPagesRow>,
    refusals: Vec<CommandIngressPagesRefusal>,
}

#[derive(serde::Deserialize)]
struct CommandIngressPagesRow {
    name: String,
    bytes: usize,
    pages: usize,
}

#[derive(serde::Deserialize)]
struct CommandIngressPagesRefusal {
    name: String,
    bytes: usize,
}

fn command_ingress_pages_fixture() -> CommandIngressPagesFixture {
    serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/📄️pages/🔣️.json")).expect("📥️command-ingress-pages fixture parses")
}

/// 🧱️ A deterministic command body — every byte a function of its offset, so a reassembly that
/// duplicates, drops or reorders one page cannot compare equal.
fn command_ingress_body(bytes: usize) -> Vec<u8> {
    (0..bytes).map(|offset| (offset % 251 + 1) as u8).collect()
}

/// ⚖️ LAW: the transport's page and byte authorities are DERIVED from the guest linear-memory budget,
/// and the spine that assembles a ceiling-sized command stays inside one guest growth unit.
///
/// 🧨️ This is the law the 64-page constant failed on both sides at once: it refused a 272 089-byte
/// contributions pack outright, and the reservation it bought was 262 272 contiguous bytes — four
/// times what a fragmented guest can be relied on to serve (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
#[test]
fn the_command_ingress_authorities_are_derived_from_the_guest_memory_budget() {
    let fixture = command_ingress_pages_fixture();
    assert_eq!(COMMAND_PAGE_MAXIMUM_BYTES, fixture.page_bytes);
    assert_eq!(COMMAND_MAXIMUM_BYTES, fixture.command_maximum_bytes);
    assert_eq!(COMMAND_MAXIMUM_PAGES, fixture.maximum_pages);
    assert_eq!(COMMAND_MAXIMUM_BYTES, semio_framework_trace::GUEST_HOST_ANSWER_CEILING_BYTES, "a command is an assembled host answer and is bound by that budget, not by one of its own");
    assert_eq!(COMMAND_MAXIMUM_PAGES, COMMAND_MAXIMUM_BYTES / COMMAND_PAGE_MAXIMUM_BYTES);
    assert!(
        CommandPageSet::reservation_bytes(COMMAND_MAXIMUM_PAGES) <= semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES,
        "a ceiling-sized page authority reserves {} B — over the {} B a routine per-command guest path may ask a fixed linear memory for",
        CommandPageSet::reservation_bytes(COMMAND_MAXIMUM_PAGES),
        semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES
    );
    eprintln!(
        "command ingress authorities: pages={COMMAND_MAXIMUM_PAGES} bytes={COMMAND_MAXIMUM_BYTES} slot={} B spine={} B ceiling={} B",
        size_of::<FixedCommandPage>(),
        CommandPageSet::reservation_bytes(COMMAND_MAXIMUM_PAGES),
        semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES
    );
    assert!(
        size_of::<FixedCommandPage>() < COMMAND_PAGE_MAXIMUM_BYTES,
        "a page slot must be a handle to its block, never the block — an inline page is what forced a fixed page ceiling"
    );
}

/// 🔪️ LAW: every fixture row splits into exactly the pages it declares and reassembles to the EXACT
/// bytes it was cut from, with no page of a multi-page command left short of the page extent.
#[test]
fn every_command_ingress_row_reassembles_to_the_exact_bytes_it_was_cut_from() {
    let fixture = command_ingress_pages_fixture();
    for row in &fixture.rows {
        let body = command_ingress_body(row.bytes);
        let cut: Vec<&[u8]> = body.chunks(COMMAND_PAGE_MAXIMUM_BYTES).collect();
        assert_eq!(cut.len(), row.pages, "row {} cuts into {} pages, not the {} it declares", row.name, cut.len(), row.pages);
        let mut pages = CommandPageSet::try_new(row.pages).unwrap_or_else(|fault| panic!("row {} declares a page authority: {fault:?}", row.name));
        assert!(
            CommandPageSet::reservation_bytes(row.pages) <= semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES,
            "row {} reserves {} B for its spine",
            row.name,
            CommandPageSet::reservation_bytes(row.pages)
        );
        for (index, chunk) in cut.iter().enumerate() {
            assert!(index + 1 == cut.len() || chunk.len() == COMMAND_PAGE_MAXIMUM_BYTES, "row {} left a nonterminal page short", row.name);
            pages.try_push(FixedCommandPage::try_copy_from(chunk).expect("a cut page")).unwrap_or_else(|(fault, _)| panic!("row {} admits page {index}: {fault:?}", row.name));
        }
        let command = PagedCommand::try_from_pages(pages).unwrap_or_else(|(fault, _)| panic!("row {} assembles: {fault:?}", row.name));
        assert_eq!(command.page_len(), row.pages);
        assert_eq!(command.byte_len(), row.bytes);
        assert_eq!(command.kind(), body[0]);
        let mut reader = PagedCommandReader::new(command);
        let mut read = Vec::with_capacity(row.bytes);
        for offset in 0..row.bytes {
            read.push(reader.read_byte().unwrap_or_else(|fault| panic!("row {} ends inside byte {offset}: {fault:?}", row.name)));
        }
        assert_eq!(read, body, "row {} did not reassemble to its own bytes", row.name);
        assert!(reader.terminal_is_empty(), "row {} left pages behind after its last byte", row.name);
        assert_eq!(reader.read_byte().expect_err("a fully read command has no further byte").code.0, "plugin.command-decode-truncated");
    }
}

/// 📃️ LAW: an over-declaration and an over-push are refused with a `Fault` the host can display, and
/// the page a saturated authority refuses is handed BACK rather than dropped.
#[test]
fn every_command_ingress_refusal_answers_a_fault_and_keeps_its_page() {
    let fixture = command_ingress_pages_fixture();
    for refusal in &fixture.refusals {
        let declared = refusal.bytes.div_ceil(COMMAND_PAGE_MAXIMUM_BYTES);
        assert_eq!(
            CommandPageSet::try_new(declared).expect_err(&format!("refusal {} has no page authority", refusal.name)).code.0,
            "plugin.command-page-count",
            "refusal {} must be refused by the declaration, before one page is copied",
            refusal.name
        );
    }
    let mut pages = CommandPageSet::try_new(2).expect("a two-page authority");
    for _ in 0..2 {
        pages.try_push(FixedCommandPage::try_copy_from(&[7; COMMAND_PAGE_MAXIMUM_BYTES]).expect("a full page")).expect("the declared pages are admitted");
    }
    let (fault, returned) = pages.try_push(FixedCommandPage::try_copy_from(b"third").expect("a page")).expect_err("a third page is over the declared authority");
    assert_eq!(fault.code.0, "plugin.command-page-count");
    assert_eq!(returned.as_slice(), b"third", "a refused page is handed back, never dropped");
}

//#endregion 📥️CommandIngressPages

#[test]
fn command_page_input_moves_only_after_actual_page_admission(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📥️borrow/🔣️.json")).unwrap();
 for case in corpus["cases"].as_array().unwrap(){
  let mut pages=CommandPageSet::try_new(case["declared"].as_u64().unwrap()as usize).unwrap();
  for _ in 0..case["occupied"].as_u64().unwrap(){pages.try_push(FixedCommandPage::try_copy_from(&[1]).unwrap()).unwrap();}
  let cursor=CommandPageCursor{owner:7,generation:11,command_index:0,command_count:1,instance:13,seq:17,kind:19,page_index:0,page_count:1,item_count:0,metadata:0};
  let bytes=vec![19;case["bytes"].as_u64().unwrap()as usize];
  let mut input=case["incoming"].as_bool().unwrap().then(||(cursor,FixedCommandPage::try_copy_from(&bytes).unwrap()));
  let original=input.as_ref().map(|(_,page)|page.as_slice().as_ptr());
  let accepted=pages.try_push_input(&mut input).is_ok_and(|cursor|cursor.is_some());
  assert_eq!(accepted,case["accepted"].as_bool().unwrap());
  assert_eq!(input.is_some(),case["remaining"].as_bool().unwrap());
  if accepted{assert_eq!(pages.pages.back().unwrap().as_slice().as_ptr(),original.unwrap());assert_eq!(pages.pages.back().unwrap().as_slice(),bytes)}
  else if let Some((_,page))=input.as_ref(){assert_eq!(Some(page.as_slice().as_ptr()),original);assert_eq!(page.as_slice(),bytes)}
 }
}

#[test]
fn command_page_sources_return_real_backing_only_under_funded_retirement(){
 use semio_framework_value::{RetainedCloneGrant,retirement::controlled::ControlledRetirement};
 for count in 0..=2{
  let mut pages=CommandPageSet::try_new(2).unwrap();
  for _ in 0..count{pages.try_push(FixedCommandPage::try_copy_from(&[19]).unwrap()).unwrap();}
  let existing=pages.pages.capacity()*size_of::<FixedCommandPage>()+count*COMMAND_PAGE_MAXIMUM_BYTES;
  let mut owner=ControlledRetirement::retain(pages);let mut born=0;let mut released=0;
  for at in 0..10000{
   if owner.terminal_is_empty(){break}
   let d=owner.next_demand(4096).unwrap();
   let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)};
   let(result,heap)=stepped(&mut owner,g);let p=result.progress();
   assert!(p.fits(g));assert_eq!(heap,(p.retained_capacity_bytes,p.released_bytes));born+=p.retained_capacity_bytes;released+=p.released_bytes;assert!(at<9999);
  }
  assert!(owner.terminal_is_empty());assert_eq!(released,existing+born);
 }
}

#[test]
fn original_page_set_admission_and_capture_post_only_actual_heap_effects(){
 use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
 let born=CommandPageSet::source_admission_demand(2).unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:born.copy_bytes,maximum_capacity_bytes:born.capacity_bytes,maximum_release_bytes:0,maximum_depth:1};
 let mut pages=None;
 for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:born.copy_bytes-1,..grant},RetainedCloneGrant{maximum_capacity_bytes:born.capacity_bytes-1,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{
  let(turn,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||CommandPageSet::admit_source_step(&mut pages,2,denied));
  assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap().progress(),RetainedCloneProgress::default());assert!(pages.is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
 let(turn,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||CommandPageSet::admit_source_step(&mut pages,2,grant));let progress=turn.result.unwrap().progress();
 assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert!(progress.fits(grant));assert!(pages.is_some());
 let cursor=CommandPageCursor{owner:7,generation:11,command_index:0,command_count:1,instance:13,seq:17,kind:19,page_index:0,page_count:1,item_count:0,metadata:0};
 let mut input=Some((cursor,FixedCommandPage::try_copy_from(&[19]).unwrap()));let pointer=input.as_ref().unwrap().1.as_slice().as_ptr();
 let d=CommandPageSet::source_capture_demand();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
 for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{
  let(turn,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||pages.as_mut().unwrap().capture_source_step(&mut input,denied));
  assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap().progress(),Default::default());assert!(input.is_some());assert!(pages.as_ref().unwrap().is_empty());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
 let(turn,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||pages.as_mut().unwrap().capture_source_step(&mut input,grant));assert!(turn.result.unwrap().progress().fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(input.is_none());assert_eq!(pages.as_ref().unwrap().pages.back().unwrap().as_slice().as_ptr(),pointer);
 let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(pages.take().unwrap());
 for at in 0..10000{
  if close.terminal_is_empty(){break}
  let d=close.next_demand(4096).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)};
  let(turn,heap)=stepped(&mut close,g);let p=turn.progress();assert!(p.fits(g));assert_eq!(heap,(p.retained_capacity_bytes,p.released_bytes));assert!(at<9999);
 }
 assert!(close.terminal_is_empty());
}

/// 🧾 The authored acknowledgement fixture decodes to the exact commit witness and re-encodes to the same JSON.
#[test]
fn original_media_ack_commit_round_trips_the_authored_fixture() {
    let text = include_str!("../🧫️fixtures/🎞️original-media-ack.json");
    let ack: OriginalMediaWireAck = serde_json::from_str(text).expect("fixture decodes");
    assert_eq!(ack.commit, Some(OriginalMediaWireCommit { operation: 8, revision: 9 }));
    assert_eq!(ack.phase, OriginalMediaWirePhase::Complete);
    assert_eq!(serde_json::to_value(&ack).unwrap(), serde_json::from_str::<serde_json::Value>(text).unwrap());
    let refused = text.replace("\"operation\": 8, \"revision\": 9, ", "").replace(", \"revision\": 9", "");
    assert!(serde_json::from_str::<OriginalMediaWireAck>(&refused).is_err());
}

#[test]
fn paid_fixed_command_page_birth_observes_physical_capacity_and_preserves_input_on_denial() {
    use semio_framework_value::RetainedWorkPoll;
    let input = command_ingress_body(377);
    let demand = FixedCommandPage::copied_source_demand(input.len()).unwrap();
    let full = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let work = FixedCommandPage::copied_source_work(input.len()).unwrap();
    let mut page = None;
    semio_framework_value_clone_source_testing::drive::warm();
    let low = RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..full };
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(low, WORK, |effect| RetainedWorkPoll::Complete(FixedCommandPage::admit_copied_source_step(&mut page, &input, effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(_)));
    assert_eq!(heap, (0, 0));
    assert!(page.is_none());
    let denied_work = semio_framework_value_clone_source_testing::drive::drive(full, work - 1, |effect| RetainedWorkPoll::Complete(FixedCommandPage::admit_copied_source_step(&mut page, &input, effect)).map_err(Into::into));
    assert!(matches!(denied_work.result.unwrap(), RetainedCloneStep::Progress(_)));
    assert!(page.is_none());
    let (refused, attempts) = semio_framework_value_testing_allocator::refuse_allocations_of_size_on_this_thread(COMMAND_PAGE_MAXIMUM_BYTES, || semio_framework_value_clone_source_testing::drive::drive(full, WORK, |effect| RetainedWorkPoll::Complete(FixedCommandPage::admit_copied_source_step(&mut page, &input, effect)).map_err(Into::into)));
    assert_eq!(attempts, 1);
    assert!(refused.result.is_err());
    assert!(page.is_none());
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(full, WORK, |effect| RetainedWorkPoll::Complete(FixedCommandPage::admit_copied_source_step(&mut page, &input, effect)).map_err(Into::into)));
    let progress = turn.result.unwrap().progress();
    assert_eq!(heap, (COMMAND_PAGE_MAXIMUM_BYTES, 0));
    assert_eq!(progress.retained_capacity_bytes, heap.0);
    assert_eq!(progress.copied_bytes, demand.copy_bytes);
    assert_eq!(page.as_ref().unwrap().as_slice(), input.as_slice());
    let pointer = page.as_ref().unwrap().as_slice().as_ptr();
    let mut pages = CommandPageSet::try_new(1).unwrap();
    let physical = COMMAND_PAGE_MAXIMUM_BYTES + pages.pages.capacity() * size_of::<FixedCommandPage>();
    let quote = CommandPageSet::source_page_capture_demand();
    let capture = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: quote.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: quote.depth };
    let denied = RetainedCloneGrant { maximum_copy_bytes: quote.copy_bytes - 1, ..capture };
    let turn = semio_framework_value_clone_source_testing::drive::drive(denied, WORK, |effect| RetainedWorkPoll::Complete(pages.capture_page_source_step(&mut page, effect)).map_err(Into::into));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(_)));
    assert!(page.is_some());
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(capture, WORK, |effect| RetainedWorkPoll::Complete(pages.capture_page_source_step(&mut page, effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
    assert_eq!(heap, (0, 0));
    assert!(page.is_none());
    assert_eq!(pages.pages.back().unwrap().as_slice().as_ptr(), pointer);
    let mut pages = Some(pages);
    let mut command = None;
    let quote = PagedCommand::source_page_seal_demand();
    let seal = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: quote.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: quote.depth };
    let denied = RetainedCloneGrant { maximum_copy_bytes: quote.copy_bytes - 1, ..seal };
    let turn = semio_framework_value_clone_source_testing::drive::drive(denied, WORK, |effect| RetainedWorkPoll::Complete(PagedCommand::seal_page_source_step(&mut pages, &mut command, effect)).map_err(Into::into));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(_)));
    assert!(pages.is_some() && command.is_none());
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(seal, WORK, |effect| RetainedWorkPoll::Complete(PagedCommand::seal_page_source_step(&mut pages, &mut command, effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
    assert_eq!(heap, (0, 0));
    assert!(pages.is_none());
    assert_eq!(command.as_ref().unwrap().front_page().unwrap().as_slice().as_ptr(), pointer);
    let mut close = ControlledRetirement::retain(command.take().unwrap());
    let mut released = 0;
    for _ in 0..10000 {
        if close.terminal_is_empty() { break; }
        let d = close.next_demand(4096).unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth.max(1) };
        let (turn, heap) = stepped(&mut close, g);
        let receipt = turn.progress();
        assert_eq!(heap, (receipt.retained_capacity_bytes, receipt.released_bytes));
        released += receipt.released_bytes;
    }
    assert!(close.terminal_is_empty());
    assert_eq!(released, physical);
}

#[test]
fn single_paid_batch_retains_its_original_page_until_driver_close() {
    use semio_framework_value::RetainedWorkPoll;
    let mut pages = CommandPageSet::try_new(1).unwrap();
    pages.try_push(FixedCommandPage::try_copy_from(&[1, 2, 3]).unwrap()).unwrap();
    let pointer = pages.pages.front().unwrap().as_slice().as_ptr();
    let mut command = Some(PagedCommand::try_from_pages(pages).unwrap());
    let mut batch = None;
    let d = CommandBatch::single_source_demand();
    let full = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: 0, maximum_depth: d.depth };
    let denied = RetainedCloneGrant { maximum_capacity_bytes: d.capacity_bytes - 1, ..full };
    semio_framework_value_clone_source_testing::drive::warm();
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(denied, WORK, |effect| RetainedWorkPoll::Complete(CommandBatch::admit_single_source_step(41, 7, 9, &mut command, &mut batch, effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(_)));
    assert_eq!(heap, (0, 0));
    assert!(command.is_some() && batch.is_none());
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(full, WORK, |effect| RetainedWorkPoll::Complete(CommandBatch::admit_single_source_step(41, 7, 9, &mut command, &mut batch, effect)).map_err(Into::into)));
    let progress = turn.result.unwrap().progress();
    assert_eq!(heap, (d.capacity_bytes, 0));
    assert_eq!(progress.retained_capacity_bytes, d.capacity_bytes);
    assert!(command.is_none());
    assert_eq!(batch.as_ref().unwrap().pages.front().unwrap().as_slice().as_ptr(), pointer);
    let mut driver = CommandBatchDriver::new(41, batch.take().unwrap());
    let mut offer = None;
    let d = driver.offered_source_demand().unwrap().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: 0, maximum_depth: d.depth };
    let denied = RetainedCloneGrant { maximum_capacity_bytes: d.capacity_bytes - 1, ..grant };
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(denied, WORK, |effect| RetainedWorkPoll::Complete(driver.offer_page_source_step(&mut offer, effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(_)));
    assert_eq!(heap, (0, 0));
    assert!(offer.is_none());
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(grant, WORK, |effect| RetainedWorkPoll::Complete(driver.offer_page_source_step(&mut offer, effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
    assert_eq!(heap, (COMMAND_PAGE_MAXIMUM_BYTES, 0));
    let (cursor, offered) = offer.take().unwrap();
    assert_eq!((cursor.instance, cursor.seq, cursor.page_count), (7, 9, 1));
    assert_eq!(offered.as_slice(), &[1, 2, 3]);
    assert_ne!(offered.as_slice().as_ptr(), pointer);
    let mut close_offer = ControlledRetirement::retain(offered);
    for _ in 0..10000 {
        if close_offer.terminal_is_empty() { break; }
        let d = close_offer.next_demand(4096).unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth.max(1) };
        let (turn, heap) = stepped(&mut close_offer, g);
        assert_eq!(heap, (turn.progress().retained_capacity_bytes, turn.progress().released_bytes));
    }
    assert!(close_offer.terminal_is_empty());
    let d = CommandBatchDriver::accepted_source_demand();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
    let denied = RetainedCloneGrant { maximum_release_bytes: d.release_bytes - 1, ..grant };
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(denied, WORK, |effect| RetainedWorkPoll::Complete(driver.accept_page_source_step(&cursor, effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(_)));
    assert_eq!(heap, (0, 0));
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(grant, WORK, |effect| RetainedWorkPoll::Complete(driver.accept_page_source_step(&cursor, effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
    assert_eq!(heap, (0, COMMAND_PAGE_MAXIMUM_BYTES));
    let mut terminal = cursor.clone();
    terminal.page_index += 1;
    let d = driver.terminal_source_demand().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(grant, WORK, |effect| RetainedWorkPoll::Complete(driver.complete_command_source_step(&terminal, effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
    assert_eq!(heap, (0, 0));
    let mut completed = false;
    for _ in 0..10 {
        let d = driver.close_source_demand().unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth.max(1) };
        let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(g, WORK, |effect| RetainedWorkPoll::Complete(driver.close_source_step(effect)).map_err(Into::into)));
        let step = turn.result.unwrap();
        assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
        if matches!(step, RetainedCloneStep::Complete(_)) { completed = true; break; }
    }
    assert!(completed);
}

#[test]
fn paid_driver_cancellation_requires_the_entire_physical_page_extent() {
    use semio_framework_value::RetainedWorkPoll;
    let mut pages = CommandPageSet::try_new(1).unwrap();
    pages.try_push(FixedCommandPage::try_copy_from(&[1, 2, 3]).unwrap()).unwrap();
    let command = PagedCommand::try_from_pages(pages).unwrap();
    let mut envelopes = CommandEnvelopeSet::try_new().unwrap();
    envelopes.try_push(CommandEnvelope { instance: 7, seq: 9, command }).unwrap();
    let mut driver = CommandBatchDriver::new(41, CommandBatch::try_new(41, envelopes).unwrap());
    semio_framework_value_clone_source_testing::drive::warm();
    let d = driver.close_source_demand().unwrap();
    assert_eq!(d.release_bytes, COMMAND_PAGE_MAXIMUM_BYTES);
    let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
    let denied = RetainedCloneGrant { maximum_release_bytes: d.release_bytes - 1, ..g };
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(denied, WORK, |effect| RetainedWorkPoll::Complete(driver.close_source_step(effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(_)));
    assert_eq!(heap, (0, 0));
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(g, WORK, |effect| RetainedWorkPoll::Complete(driver.close_source_step(effect)).map_err(Into::into)));
    assert_eq!(turn.result.unwrap().progress().released_bytes, COMMAND_PAGE_MAXIMUM_BYTES);
    assert_eq!(heap, (0, COMMAND_PAGE_MAXIMUM_BYTES));
    let mut completed = false;
    for _ in 0..10 {
        let d = driver.close_source_demand().unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth.max(1) };
        let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(g, WORK, |effect| RetainedWorkPoll::Complete(driver.close_source_step(effect)).map_err(Into::into)));
        let step = turn.result.unwrap();
        assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
        if matches!(step, RetainedCloneStep::Complete(_)) { completed = true; break; }
    }
    assert!(completed);
}

#[test]
fn incremental_fixed_page_fills_in_small_work_turns_and_closes_at_every_prefix() {
    use semio_framework_value::RetainedWorkPoll;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧩️incremental-page/🔣️.json")).unwrap();
    assert_eq!(fixture["pageBytes"].as_u64().unwrap() as usize, COMMAND_PAGE_MAXIMUM_BYTES);
    let input = command_ingress_body(fixture["sourceLength"].as_u64().unwrap() as usize);
    semio_framework_value_clone_source_testing::drive::warm();
    for cut in fixture["cancelAfter"].as_array().unwrap().iter().map(|value| Some(value.as_u64().unwrap() as usize)).chain(std::iter::once(None)) {
        let mut original = semio_framework_value_clone_source_testing::FixtureSource::from_owner(input.clone());
        let d = PartialFixedCommandPage::birth_demand(input.len()).unwrap();
        let birth = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: 0, maximum_depth: d.depth };
        let mut partial = None;
        let (refused, attempts) = semio_framework_value_testing_allocator::refuse_allocations_of_size_on_this_thread(COMMAND_PAGE_MAXIMUM_BYTES, || semio_framework_value_clone_source_testing::drive::drive(birth, 256, |effect| RetainedWorkPoll::Complete(PartialFixedCommandPage::birth_step(original.borrow().project(0, |value| value.as_slice()), &mut partial, effect)).map_err(Into::into)));
        assert_eq!(attempts, 1);
        assert!(refused.result.is_err());
        assert!(partial.is_none());
        let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(birth, 256, |effect| RetainedWorkPoll::Complete(PartialFixedCommandPage::birth_step(original.borrow().project(0, |value| value.as_slice()), &mut partial, effect)).map_err(Into::into)));
        assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
        assert_eq!(heap, (COMMAND_PAGE_MAXIMUM_BYTES, 0));
        let identity = partial.as_ref().unwrap().backing_identity().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 256 + size_of::<usize>(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let mut turns = 0;
        while partial.as_ref().unwrap().initialized() < COMMAND_PAGE_MAXIMUM_BYTES && cut.is_none_or(|cut| turns < cut) {
            let before = partial.as_ref().unwrap().initialized();
            let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(grant, 256, |effect| RetainedWorkPoll::Complete(partial.as_mut().unwrap().fill_step(original.borrow().project(0, |value| value.as_slice()), effect)).map_err(Into::into)));
            assert!(turn.result.is_ok());
            assert!(partial.as_ref().unwrap().initialized() > before);
            assert!(partial.as_ref().unwrap().initialized() - before <= 255);
            assert_eq!(heap, (0, 0));
            turns += 1;
            assert!(turns < 100);
        }
        if cut.is_some() {
            let d = partial.as_ref().unwrap().close_demand();
            let close = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
            let denied = RetainedCloneGrant { maximum_release_bytes: d.release_bytes - 1, ..close };
            let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(denied, 256, |effect| RetainedWorkPoll::Complete(partial.as_mut().unwrap().close_step(effect)).map_err(Into::into)));
            assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(_)));
            assert_eq!(heap, (0, 0));
            let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(close, 256, |effect| RetainedWorkPoll::Complete(partial.as_mut().unwrap().close_step(effect)).map_err(Into::into)));
            assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
            assert_eq!(heap, (0, COMMAND_PAGE_MAXIMUM_BYTES));
        } else {
            let d = PartialFixedCommandPage::finish_demand();
            let finish = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: d.depth };
            let mut page = None;
            let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(finish, 256, |effect| RetainedWorkPoll::Complete(PartialFixedCommandPage::finish_step(original.borrow().project(0, |value| value.as_slice()), &mut partial, &mut page, effect)).map_err(Into::into)));
            assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
            assert_eq!(heap, (0, 0));
            let page = page.unwrap();
            assert_eq!(page.as_slice(), input.as_slice());
            assert_eq!(page.as_slice().as_ptr(), identity);
            assert!(page.bytes[input.len()..].iter().all(|byte| *byte == 0));
            let mut close = ControlledRetirement::retain(page);
            for _ in 0..10000 {
                if close.terminal_is_empty() { break; }
                let d = close.next_demand(4096).unwrap();
                let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth.max(1) };
                let (turn, heap) = stepped(&mut close, g);
                assert_eq!(heap, (turn.progress().retained_capacity_bytes, turn.progress().released_bytes));
            }
            assert!(close.terminal_is_empty());
        }
        for _ in 0..10000 { if original.terminal_is_empty() { break; } original.close_once().unwrap(); }
        assert!(original.terminal_is_empty());
    }
}

#[test]
fn incremental_page_refuses_a_new_source_generation_at_the_same_address() {
    use semio_framework_value::RetainedWorkPoll;
    static PAYLOAD: [u8; 377] = [7; 377];
    let mut first = semio_framework_value_clone_source_testing::FixtureSource::from_owner(1u8);
    let mut second = semio_framework_value_clone_source_testing::FixtureSource::from_owner(2u8);
    let first_ref = first.borrow().project(0, |_| PAYLOAD.as_slice());
    let second_ref = second.borrow().project(0, |_| PAYLOAD.as_slice());
    assert_eq!(first_ref.get().as_ptr(), second_ref.get().as_ptr());
    assert_ne!(first_ref.source_identity(), second_ref.source_identity());
    let d = PartialFixedCommandPage::birth_demand(PAYLOAD.len()).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: 0, maximum_depth: d.depth };
    let mut page = None;
    semio_framework_value_clone_source_testing::drive::warm();
    let turn = semio_framework_value_clone_source_testing::drive::drive(grant, 256, |effect| RetainedWorkPoll::Complete(PartialFixedCommandPage::birth_step(first.borrow().project(0, |_| PAYLOAD.as_slice()), &mut page, effect)).map_err(Into::into));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
    let fill = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 256, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let turn = semio_framework_value_clone_source_testing::drive::drive(fill, 256, |effect| RetainedWorkPoll::Complete(page.as_mut().unwrap().fill_step(first.borrow().project(0, |_| PAYLOAD.as_slice()), effect)).map_err(Into::into));
    assert!(turn.result.is_ok());
    let prefix = page.as_ref().unwrap().initialized();
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(fill, 256, |effect| RetainedWorkPoll::Complete(page.as_mut().unwrap().fill_step(second.borrow().project(0, |_| PAYLOAD.as_slice()), effect)).map_err(Into::into)));
    assert!(turn.result.is_err());
    assert_eq!(page.as_ref().unwrap().initialized(), prefix);
    assert_eq!(heap, (0, 0));
    let d = page.as_ref().unwrap().close_demand();
    let close = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
    let (turn, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| semio_framework_value_clone_source_testing::drive::drive(close, 256, |effect| RetainedWorkPoll::Complete(page.as_mut().unwrap().close_step(effect)).map_err(Into::into)));
    assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
    assert_eq!(heap, (0, COMMAND_PAGE_MAXIMUM_BYTES));
    for owner in [&mut first, &mut second] {
        for _ in 0..10000 { if owner.terminal_is_empty() { break; } owner.close_once().unwrap(); }
        assert!(owner.terminal_is_empty());
    }
}

#[test]
fn whatever_may_be_saved_can_be_sent_for_loading() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🎭️actor/📮️shard-client/🧪️tests/📥️command-ingress-pages/🗃️archive.json")).unwrap();
    for row in vectors["rows"].as_array().unwrap() {
        let (kind, bytes) = (row["kind"].as_u64().unwrap() as u8, row["bytes"].as_u64().unwrap() as usize);
        assert_eq!(bytes.div_ceil(COMMAND_PAGE_MAXIMUM_BYTES) <= command_maximum_pages(kind), row["admitted"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn rejected_build_registry_preserves_colliding_owner_until_the_first_retires() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧩️incremental-page/📥️rejected-registry.json")).unwrap();
    let number = |name: &str| fixture[name].as_u64().unwrap() as usize;
    assert_eq!(number("capacity"), 1);
    let make = |length: usize, seq: u64| {
        let mut pages = CommandPageSet::try_new(1).unwrap();
        pages.try_push(FixedCommandPage::try_copy_from(&vec![7; length]).unwrap()).unwrap();
        let command = PagedCommand::try_from_pages(pages).unwrap();
        let mut envelopes = CommandEnvelopeSet::try_new().unwrap();
        envelopes.try_push(CommandEnvelope { instance: 1, seq, command }).unwrap();
        RejectedCommandBuild::from_admitted(envelopes)
    };
    let mut registry = RejectedCommandBuildRegistry::<1>::new();
    registry.try_insert(number("firstKey") as u64, make(number("firstBytes"), 1)).unwrap();
    let (_, held) = registry.try_insert(number("collisionKey") as u64, make(number("nextBytes"), 2)).unwrap_err();
    assert_eq!(held.remaining_pages(), 1);
    assert_eq!(held.remaining_bytes(), number("nextBytes"));
    let (terminal, visited, released) = registry.close_step(number("deniedBytes"));
    assert!(!terminal);
    assert_eq!((visited, released), (1, 0));
    assert!(!registry.can_insert(number("collisionKey") as u64));
    let (terminal, visited, released) = registry.close_step(number("admittedBytes"));
    assert!(terminal);
    assert_eq!((visited, released), (1, number("firstBytes")));
    registry.try_insert(number("collisionKey") as u64, held).unwrap();
    let (terminal, visited, released) = registry.close_step(number("admittedBytes"));
    assert!(terminal);
    assert_eq!((visited, released), (1, number("nextBytes")));
    assert!(registry.terminal_is_empty());
}

#[test]
fn fixed_command_retirement_requires_physical_page_authority_and_returns_logical_credit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧩️incremental-page/📏️fixed-retirement.json")).unwrap();
    let page_bytes = fixture["pageBytes"].as_u64().unwrap() as usize;
    let denied = fixture["deniedRelease"].as_u64().unwrap() as usize;
    let admitted = fixture["admittedRelease"].as_u64().unwrap() as usize;
    assert_eq!(page_bytes, COMMAND_PAGE_MAXIMUM_BYTES);
    for value in fixture["logicalLengths"].as_array().unwrap() {
        let length = value.as_u64().unwrap() as usize;
        let make_pages = || {
            let mut pages = CommandPageSet::try_new(1).unwrap();
            pages.try_push(FixedCommandPage::try_copy_from(&vec![7; length]).unwrap()).unwrap();
            pages
        };
        let mut command = PagedCommand::try_from_pages(make_pages()).unwrap();
        let (refused, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| command.release_front_page(denied));
        assert_eq!(refused, None);
        assert_eq!(heap, (0, 0));
        assert_eq!((command.page_len(), command.byte_len()), (1, length));
        let (released, heap) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| command.release_front_page(admitted));
        assert_eq!(released, Some((true, length)));
        assert_eq!(heap, (0, page_bytes));
        assert!(command.terminal_is_empty());
        let mut pages = make_pages();
        assert_eq!(pages.close_step(denied), (false, 0));
        assert_eq!(pages.close_step(admitted), (true, length));
        let mut envelopes = CommandEnvelopeSet::try_new().unwrap();
        envelopes.try_push(CommandEnvelope { instance: 1, seq: 1, command: PagedCommand::try_from_pages(make_pages()).unwrap() }).unwrap();
        assert_eq!(envelopes.close_step(denied), (false, 0));
        assert_eq!(envelopes.close_step(admitted), (true, length));
        let mut envelopes = CommandEnvelopeSet::try_new().unwrap();
        envelopes.try_push(CommandEnvelope { instance: 1, seq: 2, command: PagedCommand::try_from_pages(make_pages()).unwrap() }).unwrap();
        let mut driver = CommandBatchDriver::new(1, CommandBatch::try_new(1, envelopes).unwrap());
        assert_eq!(driver.close_step(denied), (false, 0));
        assert_eq!(driver.close_step(admitted), (true, length));
    }
}

#[test]
fn multi_page_close_denies_short_tail_and_credits_each_logical_byte_once() {
    let mut pages = CommandPageSet::try_new(2).unwrap();
    pages.try_push(FixedCommandPage::try_copy_from(&vec![1; COMMAND_PAGE_MAXIMUM_BYTES]).unwrap()).unwrap();
    pages.try_push(FixedCommandPage::try_copy_from(&[2; 3]).unwrap()).unwrap();
    let mut envelopes = CommandEnvelopeSet::try_new().unwrap();
    envelopes.try_push(CommandEnvelope { instance: 1, seq: 3, command: PagedCommand::try_from_pages(pages).unwrap() }).unwrap();
    let mut driver = CommandBatchDriver::new(1, CommandBatch::try_new(1, envelopes).unwrap());
    assert_eq!(driver.close_step(COMMAND_PAGE_MAXIMUM_BYTES), (false, COMMAND_PAGE_MAXIMUM_BYTES));
    assert_eq!(driver.remaining_bytes(), 3);
    assert_eq!(driver.close_step(COMMAND_PAGE_MAXIMUM_BYTES - 1), (false, 0));
    assert_eq!(driver.remaining_bytes(), 3);
    assert_eq!(driver.close_step(COMMAND_PAGE_MAXIMUM_BYTES), (true, 3));
    assert_eq!(driver.close_step(0), (true, 0));
    assert_eq!(driver.remaining_bytes(), 0);
}

#[test]
fn short_page_acknowledgements_require_whole_backing_before_retirement() {
    for terminal in [false, true] {
        let mut pages = CommandPageSet::try_new(1).unwrap();
        pages.try_push(FixedCommandPage::try_copy_from(&[1, 2, 3]).unwrap()).unwrap();
        let mut envelopes = CommandEnvelopeSet::try_new().unwrap();
        envelopes.try_push(CommandEnvelope { instance: 1, seq: 4, command: PagedCommand::try_from_pages(pages).unwrap() }).unwrap();
        let mut driver = CommandBatchDriver::new(1, CommandBatch::try_new(1, envelopes).unwrap());
        let (mut cursor, page) = driver.next_page().unwrap().unwrap();
        drop(page);
        if terminal { cursor.page_index += 1; }
        let status = if terminal { CommandIngressStatus::CommandComplete(cursor) } else { CommandIngressStatus::PageAccepted(cursor) };
        assert!(driver.observe(&status, COMMAND_PAGE_MAXIMUM_BYTES - 1).is_err());
        assert_eq!((driver.remaining_pages(), driver.remaining_bytes()), (1, 3));
        assert!(driver.observe(&status, COMMAND_PAGE_MAXIMUM_BYTES).is_ok());
        assert_eq!((driver.remaining_pages(), driver.remaining_bytes()), (0, 0));
    }
}
