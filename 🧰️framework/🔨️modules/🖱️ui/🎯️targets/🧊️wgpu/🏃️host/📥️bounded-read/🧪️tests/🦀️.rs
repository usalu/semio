//! 🧪️ Independent JSON cases exercise source custody and paged output.
use super::{BoundedClipboardReadPort, ClipboardReadProgress};
use super::super::ClipboardIoJob;
use semio_framework_job::{Generation, InteractiveJob, JobOutcomeBorrow, OperationId, OriginalJobFixtureCaller, OriginalTurnFailure, RetainedCloneGrant, RetainedCloneProgress, StepContext};

struct Source { present: bool, bytes: Vec<u8>, at: usize, calls: usize, closed: bool }
impl BoundedClipboardReadPort for Source {
    fn read(&mut self, destination: &mut [u8], cx: &mut StepContext<'_>) -> Result<ClipboardReadProgress, OriginalTurnFailure> {
        self.calls += 1;
        if self.calls % 2 == 1 { return Ok(ClipboardReadProgress::Pending); }
        if !self.present { return Ok(ClipboardReadProgress::Absent); }
        if self.at == self.bytes.len() { return Ok(ClipboardReadProgress::End); }
        let count = destination.len().min(self.bytes.len() - self.at);
        destination[..count].copy_from_slice(&self.bytes[self.at..self.at + count]);
        self.at += count;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() })?;
        Ok(ClipboardReadProgress::Data(count))
    }
    fn close(&mut self, _: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { self.closed = true; Ok(true) }
}
fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 64 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 64 << 20, maximum_depth: 128 } }
fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 32 } }
fn caller() -> OriginalJobFixtureCaller { OriginalJobFixtureCaller::admit(OperationId(91), Generation(4), stock(), || Some(0), u64::MAX, 10_000_000) }
fn close(job: &mut ClipboardIoJob, source: &mut Source, caller: &mut OriginalJobFixtureCaller) {
    job.begin_close();
    for _ in 0..4096 { if caller.turn(grant(), |cx| job.close_read_port(source, cx)).unwrap() { break; } }
    assert!(source.closed);
    for _ in 0..4096 { if job.terminal_is_empty() { break; } caller.turn(grant(), |cx| job.close_step(cx)).unwrap(); }
    assert!(job.terminal_is_empty());
}

#[test]
fn original_bounded_text_sources_publish_absent_empty_and_paged_data() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let expected = row["text"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap() as usize).into_bytes();
        let present = row["present"].as_bool().unwrap();
        let mut source = Source { present, bytes: expected.clone(), at: 0, calls: 0, closed: false };
        let mut job = ClipboardIoJob::read();
        let mut caller = caller();
        let mut result = None;
        for _ in 0..100_000 {
            let done = caller.turn(grant(), |cx| {
                if let Some(JobOutcomeBorrow::Complete { output, .. }) = job.step_with_read_port(&mut source, cx)? {
                    result = Some(output.map(|output| (0..output.page_count()).flat_map(|index| output.page(index).unwrap().iter().copied()).collect::<Vec<_>>()));
                    return Ok(true);
                }
                Ok(false)
            }).unwrap();
            if done { break; }
        }
        let result = result.expect("bounded source must finish");
        if present { let mut encoded = vec![1]; encoded.extend_from_slice(&expected); assert_eq!(result, Some(encoded)); } else { assert_eq!(result, None); }
        close(&mut job, &mut source, &mut caller);
        caller.retire(stock());
    }
}

#[test]
fn cancellation_returns_the_original_platform_recipient_and_payload() {
    let mut source = Source { present: true, bytes: vec![b'x'; 40_000], at: 0, calls: 0, closed: false };
    let mut job = ClipboardIoJob::read();
    let mut caller = caller();
    for _ in 0..12 { caller.turn(grant(), |cx| { let _ = job.step_with_read_port(&mut source, cx)?; Ok(()) }).unwrap(); }
    caller.cancel().cancel_now();
    let cancelled = caller.turn(grant(), |cx| Ok(matches!(job.step_with_read_port(&mut source, cx)?, Some(JobOutcomeBorrow::Cancelled { .. })))).unwrap();
    assert!(cancelled);
    close(&mut job, &mut source, &mut caller);
    caller.retire(stock());
}
