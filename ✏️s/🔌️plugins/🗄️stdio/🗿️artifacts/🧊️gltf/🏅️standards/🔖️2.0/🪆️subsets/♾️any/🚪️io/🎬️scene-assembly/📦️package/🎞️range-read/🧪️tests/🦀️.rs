//! 🧪️ Funded original member spans match the neutral byte corpus.
use super::{PackageMemberRange, RetirementDemand};
use super::super::intake::{PackageCollection, PackageMemberBytes, PackageSnapshotInput};
use semio_framework_value::{effect_fixture, RetainedCloneGrant};
use semio_framework_value::retirement::controlled::ControlledRetirement;

fn wide() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }
fn grant(demand: RetirementDemand) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 2, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth } }
fn snapshot_for(input: &[u8]) -> PackageSnapshotInput {
    let mut collection = PackageCollection::default(); let name = b"member.bin"; let broad = wide();
    effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| collection.begin_path(name, effect)).unwrap().unwrap();
    for _ in 0..100_000 { if collection.path_done() { break; } effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| collection.advance_path(name, effect)).unwrap(); }
    assert!(collection.path_done()); effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| collection.finish_path(effect)).unwrap().unwrap();
    effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| collection.begin_member(input.len(), effect)).unwrap().unwrap();
    let mut member = PackageMemberBytes::new(input.len()).unwrap(); let mut offset = 0;
    while offset < input.len() {
        while member.bytes().reserved_byte_slots() == 0 { effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| member.reserve(effect)).unwrap(); }
        let turn = effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| member.append_span(&input[offset..], effect)).unwrap();
        let (count, _) = turn.result.unwrap().unwrap(); offset += count;
    }
    let mut body = None; effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| member.handoff(&mut body, effect)).unwrap().unwrap();
    while collection.member_slot_demand().unwrap().is_some() { effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| collection.reserve_member_slot(effect)).unwrap(); }
    effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| collection.adopt_verified_member(&mut body, effect)).unwrap().unwrap();
    effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| collection.commit_member(effect)).unwrap().unwrap();
    let mut result = None; effect_fixture::with_effect(broad, 1 << 20, &mut None, |effect| collection.handoff(true, &mut result, effect)).unwrap().unwrap(); result.unwrap()
}

#[test]
fn member_ranges_lend_bounded_original_spans_and_cancel_cleanly() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let input = fixture["seed"].as_str().unwrap().repeat(fixture["repeat"].as_u64().unwrap() as usize);
    assert_eq!(input.len(), fixture["length"].as_u64().unwrap() as usize);
    let snapshot = snapshot_for(input.as_bytes());
    for case in fixture["cases"].as_array().unwrap() {
        let start = case["start"].as_u64().unwrap() as usize; let end = case["end"].as_u64().unwrap() as usize; let maximum = case["maxSpan"].as_u64().unwrap() as usize;
        let mut reader = PackageMemberRange::new(&snapshot, 0, start..end, maximum).unwrap();
        let (demand, work) = reader.next_demand().unwrap().unwrap();
        assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), work, &mut None, |effect| reader.prepare(effect)).unwrap().is_none());
        let one_item = RetainedCloneGrant { maximum_items: 1, ..grant(demand) };
        assert!(effect_fixture::with_effect(one_item, work, &mut None, |effect| reader.prepare(effect)).unwrap().is_none()); assert_eq!(reader.position(), start);
        let result = effect_fixture::with_effect(grant(demand), work, &mut None, |effect| reader.prepare(effect));
        if case["error"] == "invalid-range" { assert_eq!(result.unwrap_err().retained_progress().copied_items, 1); assert_eq!(reader.position(), start); }
        else {
            assert!(result.unwrap().is_some()); let mut output = Vec::new(); let mut spans = Vec::new();
            let first_pointer = if start < end { let (_, original) = effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| snapshot.member(0, effect)).unwrap().unwrap(); Some(original.contiguous_at(start).unwrap().as_ptr() as usize) } else { None };
            while !reader.is_done() {
                let (demand, work) = reader.next_demand().unwrap().unwrap();
                assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), work, &mut None, |effect| reader.next_span(effect)).unwrap().is_none());
                let before = reader.position(); let one_item = RetainedCloneGrant { maximum_items: 1, ..grant(demand) };
                assert!(effect_fixture::with_effect(one_item, work, &mut None, |effect| reader.next_span(effect)).unwrap().is_none()); assert_eq!(reader.position(), before);
                assert!(effect_fixture::with_effect(grant(demand), work - 1, &mut None, |effect| reader.next_span(effect)).unwrap().is_none()); assert_eq!(reader.position(), before);
                let (_, original) = effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| snapshot.member(0, effect)).unwrap().unwrap();
                let page = original.retained_bytes(); let page_work = semio_framework_pack_json::JsonReadSource::byte_span_work_demand(page, before).unwrap().unwrap();
                let (_, outer_work) = snapshot.member_demand(0).unwrap(); assert_eq!(work, outer_work + page_work + 1);
                let (progress, span) = effect_fixture::with_effect(grant(demand), work, &mut None, |effect| reader.next_span(effect)).unwrap().unwrap();
                assert!(progress.fits(grant(demand))); if spans.is_empty() { assert_eq!(Some(span.as_ptr() as usize), first_pointer); } let count = span.len(); spans.push(count); output.extend_from_slice(span);
                assert_eq!(reader.position(), before); assert!(reader.next_demand().is_err());
                let (demand, work) = reader.consume_demand(count).unwrap();
                assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), work, &mut None, |effect| reader.consume(count, effect)).unwrap().is_none()); assert_eq!(reader.position(), before);
                let progress = effect_fixture::with_effect(grant(demand), work, &mut None, |effect| reader.consume(count, effect)).unwrap().unwrap(); assert!(progress.fits(grant(demand))); assert_eq!(reader.position(), before + count);
            }
            assert_eq!(output, case["expected"].as_str().unwrap().as_bytes());
            assert_eq!(spans, serde_json::from_value::<Vec<usize>>(case["spans"].clone()).unwrap());
        }
        assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 64, &mut None, |effect| reader.close(effect)).unwrap().is_none()); assert!(!reader.is_closed());
        assert!(effect_fixture::with_effect(wide(), 64, &mut None, |effect| reader.close(effect)).unwrap().is_some()); assert!(reader.is_closed());
    }
    let mut missing = PackageMemberRange::new(&snapshot, 1, 0..0, 4096).unwrap();
    assert!(missing.next_demand().is_err()); effect_fixture::with_effect(wide(), 64, &mut None, |effect| missing.close(effect)).unwrap().unwrap(); drop(missing);
    let row = &fixture["partial"]; let start = row["start"].as_u64().unwrap() as usize; let end = row["end"].as_u64().unwrap() as usize;
    let maximum = row["maxSpan"].as_u64().unwrap() as usize; let count = row["consume"].as_u64().unwrap() as usize;
    let mut partial = PackageMemberRange::new(&snapshot, 0, start..end, maximum).unwrap();
    effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| partial.prepare(effect)).unwrap().unwrap();
    let (_, first) = effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| partial.next_span(effect)).unwrap().unwrap(); assert_eq!(first, row["first"].as_str().unwrap().as_bytes());
    assert!(partial.consume_demand(0).is_err()); assert!(partial.consume_demand(first.len() + 1).is_err());
    effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| partial.consume(count, effect)).unwrap().unwrap(); assert_eq!(partial.position(), start + count);
    let (_, again) = effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| partial.next_span(effect)).unwrap().unwrap(); assert_eq!(again, row["replay"].as_str().unwrap().as_bytes());
    effect_fixture::with_effect(wide(), 64, &mut None, |effect| partial.close(effect)).unwrap().unwrap(); drop(partial);
    let row = &fixture["cancel"]; let start = row["start"].as_u64().unwrap() as usize; let end = row["end"].as_u64().unwrap() as usize; let maximum = row["maxSpan"].as_u64().unwrap() as usize;
    let mut reader = PackageMemberRange::new(&snapshot, 0, start..end, maximum).unwrap();
    effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| reader.prepare(effect)).unwrap().unwrap();
    let (_, first) = effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| reader.next_span(effect)).unwrap().unwrap(); assert_eq!(first, &input.as_bytes()[start..start + first.len()]); assert_eq!(reader.position(), start);
    effect_fixture::with_effect(wide(), 64, &mut None, |effect| reader.close(effect)).unwrap().unwrap(); assert!(reader.is_closed()); drop(reader);
    let mut reopened = PackageMemberRange::new(&snapshot, 0, start..end, maximum).unwrap();
    effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| reopened.prepare(effect)).unwrap().unwrap();
    let (_, first) = effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| reopened.next_span(effect)).unwrap().unwrap();
    let expected = row["reopenPrefix"].as_str().unwrap().as_bytes(); assert_eq!(&first[..expected.len()], expected);
    effect_fixture::with_effect(wide(), 64, &mut None, |effect| reopened.close(effect)).unwrap().unwrap(); drop(reopened);
    let (_, original) = effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| snapshot.member(0, effect)).unwrap().unwrap(); assert_eq!(original.len(), input.len());
    let mut retirement = ControlledRetirement::new(snapshot).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 { if retirement.terminal_is_empty() { break; } let turn = effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| retirement.step(4096, effect)); effect_fixture::settled(turn).result.unwrap(); }
    assert!(retirement.terminal_is_empty());
}


#[test]
fn a_moved_package_can_reborrow_the_same_member_with_smaller_page_widths() {
    use super::PackageMemberRangeCursor;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let input = fixture["seed"].as_str().unwrap().repeat(fixture["repeat"].as_u64().unwrap() as usize);
    let case = &fixture["reborrow"];
    let start = case["start"].as_u64().unwrap() as usize;
    let end = case["end"].as_u64().unwrap() as usize;
    let mut owned = Some(snapshot_for(input.as_bytes()));
    let mut cursor = PackageMemberRangeCursor::new(0, start..end, 4096).unwrap();
    assert!(cursor.is_fresh());
    effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| cursor.prepare(owned.as_ref().unwrap(), effect)).unwrap().unwrap();
    for row in case["turns"].as_array().unwrap() {
        let snapshot = owned.take().unwrap();
        let width = row["width"].as_u64().unwrap() as usize;
        let expected = row["bytes"].as_str().unwrap().as_bytes();
        let before = cursor.position();
        let (demand, work) = cursor.next_demand(&snapshot).unwrap().unwrap();
        let offered = effect_fixture::with_effect(grant(demand), work, &mut None, |effect| cursor.next_span_up_to(&snapshot, width, effect)).unwrap();
        if width == 0 {
            assert!(offered.is_none());
            assert_eq!(cursor.offered(), 0);
        } else {
            let (progress, span) = offered.unwrap();
            assert!(progress.fits(grant(demand)));
            assert_eq!(span, expected);
            assert_eq!(cursor.offered(), span.len());
            let (demand, consume_work) = cursor.consume_demand(&snapshot, span.len()).unwrap();
            let exact = grant(demand);
            let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..exact };
            let denied = effect_fixture::with_effect(short, consume_work, &mut None, |effect| cursor.consume(&snapshot, span.len(), effect)).unwrap();
            assert!(denied.is_none());
            assert_eq!(cursor.position(), before);
            assert_eq!(cursor.offered(), span.len());
            effect_fixture::with_effect(grant(demand), consume_work, &mut None, |effect| cursor.consume(&snapshot, span.len(), effect)).unwrap().unwrap();
        }
        assert_eq!(cursor.position(), before + expected.len());
        owned = Some(snapshot);
    }
    assert!(cursor.is_done());
    assert_eq!(cursor.remaining(), 0);
    effect_fixture::with_effect(wide(), 64, &mut None, |effect| cursor.close(0, effect)).unwrap().unwrap();
    let mut retirement = ControlledRetirement::new(owned.unwrap()).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 {
        if retirement.terminal_is_empty() { break; }
        let turn = effect_fixture::with_effect(wide(), 1 << 20, &mut None, |effect| retirement.step(4096, effect));
        effect_fixture::settled(turn).result.unwrap();
    }
    assert!(retirement.terminal_is_empty());
}

#[test]
fn glb_layout_reads_headers_through_the_original_package_pages() {
    use super::super::glb_layout::{HeaderError, PackageGlbLayout, PackageGlbPayload};
    use crate::standards::v2_0::subsets::any::io::{export::encode_glb, import::{GlbChunkCursor, GlbChunkError, parse_gltf_document}};

    let law: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/glb-chunks.json")).unwrap();
    let mut typed = parse_gltf_document(law["document"].to_string().as_bytes()).unwrap();
    typed.buffers[0] = law["bin"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let glb = encode_glb(&typed).unwrap();
    let original = snapshot_for(&glb);
    let mut contiguous = GlbChunkCursor::start(&glb).unwrap();
    while !contiguous.advance(&glb).unwrap() {}
    let expected = contiguous.finish().unwrap();
    let broad = wide();

    for page_items in law["headerPageItems"].as_array().unwrap() {
        let span_limit = page_items.as_u64().unwrap() as usize;
        let mut reader = effect_fixture::with_effect(broad, 1024, &mut None, |effect| PackageGlbLayout::start(&original, 0, span_limit, effect)).unwrap().unwrap();
        for _ in 0..250 {
            assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1024, &mut None, |effect| reader.advance(effect)).unwrap().is_none());
            let next = effect_fixture::with_effect(broad, 1024, &mut None, |effect| reader.advance(effect)).unwrap();
            let Some(progress) = next else { break; };
            assert!(progress.fits(broad));
        }
        let mut layout = None;
        assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1024, &mut None, |effect| reader.take_layout(&mut layout, effect)).unwrap().is_none());
        assert!(layout.is_none());
        assert!(reader.result().is_some());
        effect_fixture::with_effect(broad, 1024, &mut None, |effect| reader.take_layout(&mut layout, effect)).unwrap().unwrap();
        let decoded = layout.take().unwrap();
        assert_eq!(decoded.ranges().json, expected.json);
        assert_eq!(decoded.ranges().bin, expected.bin);
        for (kind, range) in [(PackageGlbPayload::Json, &expected.json), (PackageGlbPayload::Bin, expected.bin.as_ref().unwrap())] {
            let mut chunk = effect_fixture::with_effect(broad, 1024, &mut None, |effect| decoded.begin_payload(kind, span_limit, effect)).unwrap().unwrap();
            effect_fixture::with_effect(broad, 1024, &mut None, |effect| chunk.prepare(effect)).unwrap().unwrap();
            let (_, prefix) = effect_fixture::with_effect(broad, 1024, &mut None, |effect| chunk.next_span(effect)).unwrap().unwrap();
            assert_eq!(prefix, &glb[range.start..range.start + prefix.len()]);
            effect_fixture::with_effect(broad, 1024, &mut None, |effect| chunk.close(effect)).unwrap().unwrap();
        }
        assert!(reader.is_closed());
        assert!(effect_fixture::with_effect(broad, 1024, &mut None, |effect| reader.take_layout(&mut layout, effect)).unwrap().is_none());
        assert!(layout.is_none());
    }

    let mut cancel = effect_fixture::with_effect(broad, 1024, &mut None, |effect| PackageGlbLayout::start(&original, 0, 1, effect)).unwrap().unwrap();
    for _ in 0..4 {
        effect_fixture::with_effect(broad, 1024, &mut None, |effect| cancel.advance(effect)).unwrap().unwrap();
    }
    assert!(cancel.result().is_none());
    assert!(effect_fixture::with_effect(RetainedCloneGrant::default(), 1024, &mut None, |effect| cancel.close(effect)).unwrap().is_none());
    assert!(!cancel.is_closed());
    effect_fixture::with_effect(broad, 1024, &mut None, |effect| cancel.close(effect)).unwrap().unwrap();
    effect_fixture::with_effect(broad, 1024, &mut None, |effect| cancel.close(effect)).unwrap().unwrap();
    assert!(cancel.is_closed());

    let mut invalid = glb;
    invalid[8..12].copy_from_slice(&0u32.to_le_bytes());
    let original = snapshot_for(&invalid);
    let mut broken = effect_fixture::with_effect(broad, 1024, &mut None, |effect| PackageGlbLayout::start(&original, 0, 12, effect)).unwrap().unwrap();
    let error = loop {
        match effect_fixture::with_effect(broad, 1024, &mut None, |effect| broken.advance(effect)) {
            Ok(Some(_)) => {}
            Err(error) => break error,
            Ok(None) => panic!("malformed GLB did not advance to its refusal"),
        }
    };
    assert!(matches!(error, HeaderError::Layout(GlbChunkError::LengthMismatch)));
    effect_fixture::with_effect(broad, 1024, &mut None, |effect| broken.close(effect)).unwrap().unwrap();
    assert!(broken.is_closed());
}
