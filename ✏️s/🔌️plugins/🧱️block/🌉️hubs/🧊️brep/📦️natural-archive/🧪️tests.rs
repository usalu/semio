//! 🧪️ Checks the source-bound header-to-blob pipeline and cancellation cuts.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::original_media::natural_source::NaturalBlobAction;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 128, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }
fn demand(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn paid(cx: &mut StepContext<'_>, d: RetirementDemand, run: impl FnOnce()) -> Result<bool, OriginalTurnFailure> {
    let mut ran = false;
    with_picker_original_effect(cx, |effect| {
        if !effect.funds(d, 1)? { return Ok(Default::default()); }
        if !effect.performed(1)? { return Err(ValueError::invariant("test sink was not funded")); }
        run(); ran = true;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })
    })?;
    Ok(ran)
}

struct Sink { bytes: Vec<u8>, begun: bool, closed: bool }
impl NaturalBlobSink for Sink {
    fn demand(&self, action: NaturalBlobAction) -> Result<(RetirementDemand, u64), ValueError> {
        Ok((demand(match action { NaturalBlobAction::Append(n) => n + std::mem::size_of::<usize>(), NaturalBlobAction::Commit => std::mem::size_of::<NaturalBlobReceipt>(), _ => 1 }), 1))
    }
    fn begin(&mut self, _: NaturalBlobReceipt, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { paid(cx, demand(1), || self.begun = true) }
    fn append(&mut self, offset: u64, bytes: &[u8], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        assert!(self.begun); assert_eq!(offset as usize, self.bytes.len());
        paid(cx, demand(bytes.len() + std::mem::size_of::<usize>()), || self.bytes.extend_from_slice(bytes))
    }
    fn commit(&mut self, expected: NaturalBlobReceipt, cx: &mut StepContext<'_>) -> Result<Option<NaturalBlobReceipt>, OriginalTurnFailure> {
        assert_eq!(expected.length, self.bytes.len() as u64);
        Ok(paid(cx, demand(std::mem::size_of::<NaturalBlobReceipt>()), || {})?.then_some(expected))
    }
    fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { paid(cx, demand(1), || self.closed = true) }
}

#[test]
fn large_archive_uses_the_original_source_through_header_and_blob() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📦️carrier/🧪️limits.json")).unwrap();
    let row = fixture["cases"].as_array().unwrap().iter().find(|row| row["name"] == "large archive pack").unwrap();
    let count = row["packBytes"].as_u64().unwrap() as usize;
    let id = row["fixtureId"].as_str().unwrap();
    let byte = row["fixturePackByte"].as_u64().unwrap() as u8;
    let file = super::super::encode_source_carrier(id, super::super::Unit::Millimetre, super::super::Frame::ZUp, &vec![byte; count]).unwrap();
    for cut in [None, Some(0), Some(5), Some(600)] {
        let bytes = PagedBytes::<131072>::try_from_slice(&file).unwrap();
        let pointer = bytes.retained_bytes().contiguous_at(0).unwrap().as_ptr();
        let mut source = Some(ControlledRetirement::new(bytes).unwrap_or_else(|_| panic!("source owner")));
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(731), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 24);
        caller.retain_dispatch().unwrap();
        let mut reader = None; assert!(caller.turn(grant(), |cx| NaturalPagedRead::admit(&mut source, &mut reader, cx)).unwrap());
        let mut header = None; assert!(caller.turn(grant(), |cx| NaturalBrepHeader::admit(&mut reader, &mut header, cx)).unwrap());
        let mut archive = None;
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() };
        assert!(!caller.turn(denied, |cx| NaturalBrepArchive::admit(&mut header, &mut archive, cx)).unwrap());
        assert!(header.is_some());
        assert!(caller.turn(grant(), |cx| NaturalBrepArchive::admit(&mut header, &mut archive, cx)).unwrap());
        let mut archive = archive.unwrap();
        let mut sink = Sink { bytes: Vec::with_capacity(file.len()), begun: false, closed: false };
        let mut receipt = None;
        for turn in 0..10000 {
            if cut == Some(turn) { caller.cancel().cancel_now(); break; }
            if let Some(value) = caller.turn(grant(), |cx| archive.advance(&mut sink, cx)).unwrap() { receipt = Some(value); break; }
        }
        if cut.is_none() {
            let receipt = receipt.unwrap();
            assert_eq!(receipt.length, file.len() as u64);
            let digest: String = receipt.blake3.iter().map(|byte| format!("{byte:02x}")).collect();
            assert_eq!(digest, row["archiveBlake3"].as_str().unwrap());
            assert_eq!(archive.source_id(), Some(id)); assert_eq!(archive.pack_range(), Some(14..14 + count));
            assert_eq!(sink.bytes, file);
        } else { assert!(receipt.is_none()); }
        let mut returned = None;
        for _ in 0..10000 { if caller.turn(grant(), |cx| cx.with_original_retirement(|cx| archive.close(&mut sink, &mut returned, cx))).unwrap() { break; } }
        let mut owner = returned.unwrap();
        assert_eq!(owner.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr(), pointer);
        if sink.begun { assert!(sink.closed); }
        for _ in 0..10000 {
            if owner.terminal_is_empty() { break; }
            caller.turn(grant(), |cx| cx.with_original_retirement(|cx| { let body = cx.retained_grant().maximum_copy_bytes; let d = owner.next_demand(body)?; close_original_effect_step(cx, d, |effect| owner.step(body, effect))?; Ok(()) })).unwrap();
        }
        assert!(owner.terminal_is_empty()); drop(owner); drop(archive); caller.retire(grant());
    }
}
