use super::*;

#[test]
fn neutral_plan_cases_match_exact_chunk_decisions() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    assert_eq!(fixture["chunkBytes"].as_u64().unwrap() as usize, ArtifactOutputChunks::CHUNK_BYTES);
    for case in fixture["cases"].as_array().unwrap() {
        let total = case["total"].as_u64().unwrap() as usize;
        let sent = case["sent"].as_u64().unwrap() as usize;
        let pending = case["pending"].as_u64().map(|value| value as usize);
        let action = decision(total, sent, pending, case["output"].as_bool().unwrap(), case["complete"].as_bool().unwrap()).unwrap();
        assert_eq!(action.name(), case["action"].as_str().unwrap());
    }
    assert!(decision(84, 0, None, false, true).is_err());
    assert!(decision(84, 85, None, false, false).is_err());
}

use semio_framework_job::{OriginalJobFixtureCaller, OperationId, Generation, close_original_effect_step};
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};

fn now() -> Option<u64> { Some(1000) }
fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 134217728, maximum_capacity_bytes: 268435456, maximum_release_bytes: 536870912, maximum_depth: 4096 } }

struct FixtureProducer { bytes: Vec<u8>, offset: usize, blocked: bool }
impl StlByteProducer for FixtureProducer {
    fn total_bytes(&self) -> u64 { self.bytes.len() as u64 }
    fn has_output(&self) -> bool { !self.blocked && self.offset < self.bytes.len() }
    fn is_complete(&self) -> bool { self.offset == self.bytes.len() }
    fn drain(&mut self, out: &mut [u8]) -> usize {
        let count = out.len().min(self.bytes.len() - self.offset);
        out[..count].copy_from_slice(&self.bytes[self.offset..self.offset + count]);
        self.offset += count;
        count
    }
}

fn finish_sink(sink: &mut StlOutputSink, cx: &mut StepContext<'_>) {
    for _ in 0..65536 { if sink.terminal_is_empty() { return; } sink.close_step(cx).unwrap(); }
    panic!("sink retirement did not finish");
}

fn finish_output(output: ArtifactOutputChunks, cx: &mut StepContext<'_>) {
    let mut owned = ControlledRetirement::new(output).unwrap_or_else(|_| panic!("output retirement unsupported"));
    for _ in 0..65536 {
        if owned.terminal_is_empty() { return; }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = owned.next_demand(body).unwrap();
        close_original_effect_step(cx, demand, |effect| owned.step(body, effect)).unwrap();
    }
    panic!("output retirement did not finish");
}

#[test]
fn original_source_streams_transfers_and_retires_chunks() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let length = fixture["stream"]["length"].as_u64().unwrap() as usize;
    let modulo = fixture["stream"]["modulo"].as_u64().unwrap() as usize;
    let expected: Vec<u8> = (0..length).map(|i| (i % modulo) as u8).collect();
    let mut producer = FixtureProducer { bytes: expected.clone(), offset: 0, blocked: true };
    let mut parent = OriginalJobFixtureCaller::admit(OperationId(811), Generation(4), stock(), now, 1500, 100000);
    let mut cx = parent.lend_context();
    let mut sink = None;
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..cx.retained_grant() };
    assert!(!cx.with_retained_loan(denied, |cx| StlOutputSink::begin_original(length as u64, length, &mut sink, cx)).unwrap());
    assert!(sink.is_none());
    assert!(StlOutputSink::begin_original(length as u64, length, &mut sink, &mut cx).unwrap());
    let sink = sink.as_mut().unwrap();
    for _ in 0..65536 { if sink.advance(&mut producer, &mut cx).unwrap() == SinkStep::NeedInput { break; } }
    assert_eq!(sink.advance(&mut producer, &mut cx).unwrap(), SinkStep::NeedInput);
    producer.blocked = false;
    let mut ready = false;
    for _ in 0..65536 { if sink.advance(&mut producer, &mut cx).unwrap() == SinkStep::Ready { ready = true; break; } }
    assert!(ready);
    let mut output = None;
    for _ in 0..65536 { if let Some(value) = sink.take(&mut cx).unwrap() { output = Some(value); break; } }
    let output = output.expect("sealed output");
    let sizes: Vec<usize> = fixture["stream"]["chunks"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect();
    let mut observed = Vec::new();
    for (index, size) in sizes.iter().enumerate() {
        output.with_original_page_at(index, &mut cx, |page, total, _| { let page = page.unwrap(); assert_eq!(total, length); assert_eq!(page.len(), *size); observed.extend_from_slice(page); Ok(()) }).unwrap().unwrap();
    }
    assert_eq!(observed, expected);
    finish_sink(sink, &mut cx);
    finish_output(output, &mut cx);
    drop(cx);
    drop(sink);
    parent.retire(stock());
}

#[test]
fn cancellation_retires_an_unpublished_partial_page() {
    let mut producer = FixtureProducer { bytes: vec![7; 9000], offset: 0, blocked: false };
    let mut parent = OriginalJobFixtureCaller::admit(OperationId(812), Generation(4), stock(), now, 1500, 100000);
    let mut cx = parent.lend_context();
    let mut sink = None;
    assert!(StlOutputSink::begin_original(9000, 9000, &mut sink, &mut cx).unwrap());
    let sink = sink.as_mut().unwrap();
    for _ in 0..65536 {
        sink.advance(&mut producer, &mut cx).unwrap();
        if sink.owner().unwrap().pending.as_ref().is_some_and(|page| !page.is_empty()) { break; }
    }
    assert!(sink.owner().unwrap().pending.as_ref().is_some_and(|page| !page.is_empty()));
    drop(cx);
    parent.cancel().cancel_now();
    parent.fund_fuel(100000);
    let mut cx = parent.lend_context();
    finish_sink(sink, &mut cx);
    drop(cx);
    drop(sink);
    parent.retire(stock());
}
