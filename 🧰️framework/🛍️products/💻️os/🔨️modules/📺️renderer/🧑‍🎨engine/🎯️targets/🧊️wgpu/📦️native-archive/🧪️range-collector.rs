//! 🧪️ Paid collection of an exact verified native range.
use super::*;
use crate::verified_blob::NativeBlobVerification;
use semio_framework_blob_folder::BlobFolder;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
use semio_framework_replication_mutation::{address_text, parse_address_text, ByteTreeWriter};
use std::sync::atomic::{AtomicU64, Ordering};

struct Folder(std::path::PathBuf);
impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

#[test]
fn collector_retains_exact_verified_bytes_until_frontier_commit() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️range-collector.json")).unwrap();
    let size = law["size"].as_u64().unwrap() as usize;
    let input: Vec<u8> = (0..size).map(|i| ((i * 31 + 17) % 251) as u8).collect();
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = format!("semio-range-collector-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let root = std::env::var_os("SEMIO_TEST_TEMP_DIR").map(Into::into).unwrap_or_else(std::env::temp_dir);
    let folder = Folder(root.join(name));
    let store = BlobFolder::in_folder(&folder.0);
    let hash = parse_address_text(&store.write_content(&input).unwrap()).unwrap();
    let file = ByteReference { root: hash, byte_size: size as u64 };
    let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4 << 20, maximum_capacity_bytes: 4 << 20, maximum_release_bytes: 4 << 20, maximum_depth: 64 };
    let mut source = OriginalJobFixtureCaller::admit(OperationId(951), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 10_000_000);
    source.retain_dispatch().unwrap();
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(952), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 10_000_000);
    let from = law["from"].as_u64().unwrap();
    let to = law["to"].as_u64().unwrap();
    let mut slot = None;
    source.with_source_effect(grant, |effect| NativeRangeCollector::admit(file, from, to, &mut slot, effect)).ok().unwrap().unwrap();
    let mut incomplete = slot;
    let mut early = None;
    assert!(source.with_source_effect(grant, |effect| crate::range_handback::NativeRangeHandback::admit(&mut incomplete, &mut early, effect)).ok().unwrap().is_err());
    assert!(early.is_none());
    let mut collector = incomplete.take().unwrap();
    let link = collector.next().unwrap();
    let mut descriptor = store.open_exact(&hash, input.len()).unwrap();
    let mut blob = None;
    source.with_source_effect(grant, |effect| NativeBlobVerification::admit(link, &mut descriptor, &mut blob, effect)).ok().unwrap().unwrap();
    let mut blob = blob.unwrap();
    assert!(collector.ready_bytes().is_none());
    assert!(source.with_source_effect(grant, |effect| collector.step(&blob, effect)).ok().unwrap().is_err());
    for _ in 0..16 {
        if blob.verified().is_some() { break; }
        source.with_source_effect(grant, |effect| blob.step(effect)).ok().unwrap().unwrap();
    }
    assert!(blob.verified().is_some());
    let underfunded = RetainedCloneGrant { maximum_items: 1, ..grant };
    if let Ok(result) = source.with_source_effect(underfunded, |effect| collector.step(&blob, effect)) {
        assert_eq!(result.unwrap(), RetainedCloneProgress::default());
    }
    assert_eq!(collector.collected(), 0);
    assert!(collector.ready_bytes().is_none());
    assert!(foreign.with_source_effect(grant, |effect| collector.step(&blob, effect)).ok().unwrap().is_err());
    for row in law["steps"].as_array().unwrap() {
        source.with_source_effect(grant, |effect| collector.step(&blob, effect)).ok().unwrap().unwrap();
        assert_eq!(collector.collected() as u64, row["copied"].as_u64().unwrap());
        assert_eq!(collector.ready_bytes().is_some(), row["ready"].as_bool().unwrap());
    }
    let output = collector.ready_bytes().unwrap();
    assert_eq!(output, &input[from as usize..to as usize]);
    let mut writer = ByteTreeWriter::default();
    writer.push(output, &mut |_, _| {}).unwrap();
    let reference = writer.finish(&mut |_, _| {}).unwrap();
    assert_eq!(address_text(&reference.root), law["outputHash"].as_str().unwrap());
    let handback_law: serde_json::Value = serde_json::from_str(include_str!("🧪️range-handback.json")).unwrap();
    let events = handback_law["events"].as_array().unwrap();
    let mut input_slot = Some(collector);
    let mut handback_slot = None;
    assert!(foreign.with_source_effect(grant, |effect| crate::range_handback::NativeRangeHandback::admit(&mut input_slot, &mut handback_slot, effect)).ok().unwrap().is_err());
    assert!(input_slot.is_some() && handback_slot.is_none());
    source.with_source_effect(grant, |effect| crate::range_handback::NativeRangeHandback::admit(&mut input_slot, &mut handback_slot, effect)).ok().unwrap().unwrap();
    assert!(input_slot.is_none());
    let mut handback = handback_slot.unwrap();
    let underfunded = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    {
        let owner = &mut handback;
        if let Ok(result) = source.with_source_effect(underfunded, move |effect| owner.prepare(effect)) {
            assert!(result.unwrap().is_none());
        }
    }
    assert_eq!(handback.offset() as u64, events[0]["offset"].as_u64().unwrap());
    {
        let owner = &mut handback;
        let abandoned = source.with_source_effect(grant, move |effect| owner.prepare(effect)).ok().unwrap().unwrap().unwrap();
        assert_eq!(abandoned.bytes().unwrap().len(), handback_law["maximumFragment"].as_u64().unwrap() as usize);
        drop(abandoned);
    }
    assert_eq!(handback.offset() as u64, events[2]["offset"].as_u64().unwrap());
    let mut received = Vec::new();
    {
        let owner = &mut handback;
        let mut fragment = source.with_source_effect(grant, move |effect| owner.prepare(effect)).ok().unwrap().unwrap().unwrap();
        if let Ok(result) = source.with_source_effect(underfunded, |effect| fragment.commit(effect)) { assert!(!result.unwrap().0); }
        assert!(foreign.with_source_effect(grant, |effect| fragment.commit(effect)).ok().unwrap().is_err());
        received.extend_from_slice(fragment.bytes().unwrap());
        assert!(source.with_source_effect(grant, |effect| fragment.commit(effect)).ok().unwrap().unwrap().0);
    }
    assert_eq!(handback.offset() as u64, events[6]["offset"].as_u64().unwrap());
    {
        let owner = &mut handback;
        let mut fragment = source.with_source_effect(grant, move |effect| owner.prepare(effect)).ok().unwrap().unwrap().unwrap();
        received.extend_from_slice(fragment.bytes().unwrap());
        assert!(source.with_source_effect(grant, |effect| fragment.commit(effect)).ok().unwrap().unwrap().0);
    }
    assert_eq!(handback.offset() as u64, events[8]["offset"].as_u64().unwrap());
    assert!(handback.is_drained());
    assert_eq!(received, input[from as usize..to as usize]);
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(handback);
    for _ in 0..8 {
        if retirement.terminal_is_empty() { break; }
        let demand = retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| retirement.step(grant.maximum_copy_bytes, effect))).unwrap();
    }
    assert!(retirement.terminal_is_empty());

    let recipient_law: serde_json::Value = serde_json::from_str(include_str!("🧪️range-recipient.json")).unwrap();
    let mut second_slot = None;
    source.with_source_effect(grant, |effect| NativeRangeCollector::admit(file, from, to, &mut second_slot, effect)).ok().unwrap().unwrap();
    let mut second = second_slot.unwrap();
    for _ in 0..8 {
        if second.ready_bytes().is_some() { break; }
        source.with_source_effect(grant, |effect| second.step(&blob, effect)).ok().unwrap().unwrap();
    }
    assert!(second.ready_bytes().is_some());
    let mut second_slot = Some(second);
    let mut source_slot = None;
    source.with_source_effect(grant, |effect| crate::range_handback::NativeRangeHandback::admit(&mut second_slot, &mut source_slot, effect)).ok().unwrap().unwrap();
    let mut handback = source_slot.unwrap();
    let mut cancel_slot = None;
    source.with_source_effect(grant, |effect| crate::range_recipient::NativeRangeRecipient::admit(&handback, &mut cancel_slot, effect)).ok().unwrap().unwrap();
    let mut cancelled = cancel_slot.unwrap();
    source.with_source_effect(grant, |effect| cancelled.reserve(effect)).ok().unwrap().unwrap();
    source.with_source_effect(grant, |effect| cancelled.step(&mut handback, effect)).ok().unwrap().unwrap();
    assert_eq!(cancelled.pending(), 256);
    assert_eq!(handback.offset(), 0);
    for _ in 0..64 {
        if cancelled.terminal_is_empty() { break; }
        let d = cancelled.retirement_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| semio_framework_job::close_original_source_effect_step(cx, d, |effect| cancelled.retire_step(grant.maximum_copy_bytes, effect))).unwrap();
    }
    assert!(cancelled.terminal_is_empty());
    assert_eq!(handback.offset(), 0);
    let mut cancelled_retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(cancelled);
    for _ in 0..8 {
        if cancelled_retirement.terminal_is_empty() { break; }
        let d = cancelled_retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, d, |effect| cancelled_retirement.step(grant.maximum_copy_bytes, effect))).unwrap();
    }
    assert!(cancelled_retirement.terminal_is_empty());
    let mut recipient_slot = None;
    source.with_source_effect(grant, |effect| crate::range_recipient::NativeRangeRecipient::admit(&handback, &mut recipient_slot, effect)).ok().unwrap().unwrap();
    let mut recipient = recipient_slot.unwrap();
    assert!(!recipient.locally_complete(&handback));
    assert!(recipient.completed_body(&handback).is_none());
    assert!(foreign.with_source_effect(grant, |effect| recipient.reserve(effect)).ok().unwrap().is_err());
    source.with_source_effect(grant, |effect| recipient.reserve(effect)).ok().unwrap().unwrap();
    let mut other_input = input.clone();
    other_input[0] ^= 1;
    let other_hash = parse_address_text(&store.write_content(&other_input).unwrap()).unwrap();
    let other_file = ByteReference { root: other_hash, byte_size: file.byte_size };
    let mut other_slot = None;
    source.with_source_effect(grant, |effect| NativeRangeCollector::admit(other_file, from, to, &mut other_slot, effect)).ok().unwrap().unwrap();
    let mut other_collector = other_slot.unwrap();
    let other_link = other_collector.next().unwrap();
    let mut other_descriptor = store.open_exact(&other_hash, other_input.len()).unwrap();
    let mut other_blob_slot = None;
    source.with_source_effect(grant, |effect| NativeBlobVerification::admit(other_link, &mut other_descriptor, &mut other_blob_slot, effect)).ok().unwrap().unwrap();
    let mut other_blob = other_blob_slot.unwrap();
    for _ in 0..16 {
        if other_blob.verified().is_some() { break; }
        source.with_source_effect(grant, |effect| other_blob.step(effect)).ok().unwrap().unwrap();
    }
    assert!(other_blob.verified().is_some());
    for _ in 0..8 {
        if other_collector.ready_bytes().is_some() { break; }
        source.with_source_effect(grant, |effect| other_collector.step(&other_blob, effect)).ok().unwrap().unwrap();
    }
    assert!(other_collector.ready_bytes().is_some());
    let mut other_slot = Some(other_collector);
    let mut other_handback_slot = None;
    source.with_source_effect(grant, |effect| crate::range_handback::NativeRangeHandback::admit(&mut other_slot, &mut other_handback_slot, effect)).ok().unwrap().unwrap();
    let mut other_handback = other_handback_slot.unwrap();
    assert!(source.with_source_effect(grant, |effect| recipient.step(&mut other_handback, effect)).ok().unwrap().is_err());
    assert_eq!((recipient.copied(), recipient.pending(), other_handback.offset()), (0, 0, 0));
    let mut other_retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(other_handback);
    for _ in 0..8 {
        if other_retirement.terminal_is_empty() { break; }
        let d = other_retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, d, |effect| other_retirement.step(grant.maximum_copy_bytes, effect))).unwrap();
    }
    assert!(other_retirement.terminal_is_empty());
    let mut other_retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(other_blob);
    for _ in 0..8 {
        if other_retirement.terminal_is_empty() { break; }
        let d = other_retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, d, |effect| other_retirement.step(grant.maximum_copy_bytes, effect))).unwrap();
    }
    assert!(other_retirement.terminal_is_empty());
    assert!(foreign.with_source_effect(grant, |effect| recipient.step(&mut handback, effect)).ok().unwrap().is_err());
    let underfunded = RetainedCloneGrant { maximum_items: 2, ..grant };
    if let Ok(result) = source.with_source_effect(underfunded, |effect| recipient.step(&mut handback, effect)) {
        assert_eq!(result.unwrap(), RetainedCloneProgress::default());
    }
    assert_eq!((recipient.copied(), recipient.pending(), handback.offset()), (0, 0, 0));
    for row in recipient_law["steps"].as_array().unwrap() {
        source.with_source_effect(grant, |effect| recipient.step(&mut handback, effect)).ok().unwrap().unwrap();
        assert_eq!(recipient.copied() as u64, row["copied"].as_u64().unwrap());
        assert_eq!(recipient.pending() as u64, row["pending"].as_u64().unwrap());
        assert_eq!(handback.offset() as u64, row["offset"].as_u64().unwrap());
        assert_eq!(recipient.completed_body(&handback).is_some(), row["complete"].as_bool().unwrap());
    }
    let identity = {
        let body = recipient.completed_body(&handback).unwrap();
        assert_eq!(body.len(), (to - from) as usize);
        assert!(body.matches(file, from, to));
        assert!(!body.matches(other_file, from, to));
        assert!(!body.matches(file, from + 1, to + 1));
        let url = format!("semio-blob:{}:{}b", address_text(&file.root), file.byte_size);
        assert!(body.matches_url(&url, from, to));
        assert!(source.with_source_effect(grant, |effect| body.matches_source(effect)).ok().unwrap());
        assert!(!foreign.with_source_effect(grant, |effect| body.matches_source(effect)).ok().unwrap());
        assert!(!body.matches_url(url.trim_end_matches('b'), from, to));
        body.identity()
    };
    let mut response = None;
    assert!(foreign.with_source_effect(grant, |effect| recipient.take_into(&handback, identity, &mut response, effect)).ok().unwrap().is_err());
    assert!(response.is_none());
    source.with_source_effect(grant, |effect| recipient.take_into(&handback, identity, &mut response, effect)).ok().unwrap().unwrap();
    assert!(recipient.completed_body(&handback).is_none());
    assert_eq!(response.as_deref().unwrap(), &input[from as usize..to as usize]);
    let mut response_retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(response.take().unwrap());
    for _ in 0..32 {
        if response_retirement.terminal_is_empty() { break; }
        let demand = response_retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| response_retirement.step(grant.maximum_copy_bytes, effect))).unwrap();
    }
    assert!(response_retirement.terminal_is_empty());
    let mut recipient_retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(recipient);
    for _ in 0..8 {
        if recipient_retirement.terminal_is_empty() { break; }
        let demand = recipient_retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| recipient_retirement.step(grant.maximum_copy_bytes, effect))).unwrap();
    }
    assert!(recipient_retirement.terminal_is_empty());
    let mut handback_retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(handback);
    for _ in 0..8 {
        if handback_retirement.terminal_is_empty() { break; }
        let demand = handback_retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| handback_retirement.step(grant.maximum_copy_bytes, effect))).unwrap();
    }
    assert!(handback_retirement.terminal_is_empty());
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(blob);
    for _ in 0..8 {
        if retirement.terminal_is_empty() { break; }
        let demand = retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| retirement.step(grant.maximum_copy_bytes, effect))).unwrap();
    }
    assert!(retirement.terminal_is_empty());
    source.retire(grant);
    foreign.retire(grant);
}

#[test]
fn collector_crosses_verified_tree_nodes_and_exact_chunk_boundaries() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️range-collector.json")).unwrap();
    let row = &law["cross"];
    let mut input = vec![row["left"].as_u64().unwrap() as u8; row["size"].as_u64().unwrap() as usize];
    *input.last_mut().unwrap() = row["right"].as_u64().unwrap() as u8;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = format!("semio-range-cross-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let root = std::env::var_os("SEMIO_TEST_TEMP_DIR").map(Into::into).unwrap_or_else(std::env::temp_dir);
    let folder = Folder(root.join(name));
    let store = BlobFolder::in_folder(&folder.0);
    let mut writer = ByteTreeWriter::default();
    let mut save = |hash, bytes: Vec<u8>| {
        assert_eq!(store.write_content(&bytes).unwrap(), address_text(&hash));
    };
    writer.push(&input, &mut save).unwrap();
    let file = writer.finish(&mut save).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 64 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 64 << 20, maximum_depth: 64 };
    let mut source = OriginalJobFixtureCaller::admit(OperationId(953), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 30_000_000);
    source.retain_dispatch().unwrap();
    let mut slot = None;
    source.with_source_effect(grant, |effect| NativeRangeCollector::admit(file, row["from"].as_u64().unwrap(), row["to"].as_u64().unwrap(), &mut slot, effect)).ok().unwrap().unwrap();
    let mut collector = slot.unwrap();
    let mut blobs = 0;
    while let Some(link) = collector.next() {
        let length = semio_framework_replication_mutation::ByteTreeReceiptVerifier::expected_len(&link).unwrap();
        let mut descriptor = store.open_exact(&link.hash, length).unwrap();
        let mut slot = None;
        source.with_source_effect(grant, |effect| NativeBlobVerification::admit(link, &mut descriptor, &mut slot, effect)).ok().unwrap().unwrap();
        let mut blob = slot.unwrap();
        for _ in 0..1024 {
            if blob.verified().is_some() { break; }
            source.with_source_effect(grant, |effect| blob.step(effect)).ok().unwrap().unwrap();
        }
        assert!(blob.verified().is_some());
        for _ in 0..8 {
            if collector.next() != Some(link) { break; }
            assert!(collector.ready_bytes().is_none());
            source.with_source_effect(grant, |effect| collector.step(&blob, effect)).ok().unwrap().unwrap();
        }
        assert_ne!(collector.next(), Some(link));
        let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(blob);
        for _ in 0..8 {
            if retirement.terminal_is_empty() { break; }
            let demand = retirement.next_demand(grant.maximum_copy_bytes).unwrap();
            source.bare_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| retirement.step(grant.maximum_copy_bytes, effect))).unwrap();
        }
        assert!(retirement.terminal_is_empty());
        blobs += 1;
    }
    assert_eq!(blobs, 3);
    let output = collector.ready_bytes().unwrap();
    assert_eq!(output, &input[row["from"].as_u64().unwrap() as usize..row["to"].as_u64().unwrap() as usize]);
    let mut writer = ByteTreeWriter::default();
    writer.push(output, &mut |_, _| {}).unwrap();
    assert_eq!(address_text(&writer.finish(&mut |_, _| {}).unwrap().root), row["outputHash"].as_str().unwrap());
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(collector);
    for _ in 0..8 {
        if retirement.terminal_is_empty() { break; }
        let demand = retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| retirement.step(grant.maximum_copy_bytes, effect))).unwrap();
    }
    assert!(retirement.terminal_is_empty());
    source.retire(grant);
}
