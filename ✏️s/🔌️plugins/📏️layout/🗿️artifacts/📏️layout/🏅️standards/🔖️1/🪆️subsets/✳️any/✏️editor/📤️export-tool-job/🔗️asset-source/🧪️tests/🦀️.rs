//! 🧪️ Fixture producer lends one genuine source to two document links.
use super::*;
use semio_framework_job::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value_clone_source_testing::FixtureSource;
use std::cell::Cell;

struct FixtureProvider {
    source: FixtureSource<Vec<u8>>,
    parent_identity: u64,
    revision: [u8; 32],
    key: String,
    calls: Cell<usize>,
}
impl PackageAssetProvider for FixtureProvider {
    type Bytes = Vec<u8>;

    fn read<'a>(&'a self, request: &PackageAssetRequest<'_>, cx: &mut StepContext<'_>) -> Result<PackageAssetRead<'a, Self::Bytes>, OriginalTurnFailure> {
        self.calls.set(self.calls.get() + 1);
        if request.parent.source_identity() != self.parent_identity || request.revision != self.revision {
            return Err(ValueError::invariant("fixture source qualification changed").into());
        }
        if request.link()?.hash != self.key { return Ok(PackageAssetRead::Missing); }
        let bytes = std::mem::size_of::<RetainedCloneRef<'_, Vec<u8>>>();
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(PackageAssetRead::Pending); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(PackageAssetRead::Ready(self.source.borrow()))
    }
}

#[test]
fn original_fixture_source_rejects_stale_requests_and_keeps_shared_bytes() {
    let row: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let bytes: Vec<u8> = serde_json::from_value(row["bytes"].clone()).unwrap();
    let key = row["blobKey"].as_str().unwrap();
    let mut snapshot = semio_s_artifact_layout_layout_model::snapshot::empty_layout_snapshot();
    for id in row["links"].as_array().unwrap() {
        snapshot.links.push(ImageLink { id: id.as_str().unwrap().into(), path: "tile.bin".into(), hash: key.into(), width: 0, height: 0, dpi: 0, color_profile: None, state: Some("ready".into()), proxy_data_url: None, artifact_kind: String::new(), artifact_ref: String::new() });
    }
    snapshot.links.push(ImageLink { id: "missing".into(), path: "missing.bin".into(), hash: "fixture:missing".into(), width: 0, height: 0, dpi: 0, color_profile: None, state: Some("missing".into()), proxy_data_url: None, artifact_kind: String::new(), artifact_ref: String::new() });
    let parent = FixtureSource::from_owner(snapshot);
    let provider = FixtureProvider { source: FixtureSource::from_owner(bytes.clone()), parent_identity: parent.borrow().source_identity(), revision: [7; 32], key: key.into(), calls: Cell::new(0) };
    let g = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(904), Generation(1), g, semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    let request = |index, revision, generation| PackageAssetRequest { parent: parent.borrow(), link_index: index, revision, operation: OperationId(904), generation };
    assert!(matches!(caller.turn(RetainedCloneGrant { maximum_copy_bytes: 0, ..g }, |cx| read_original_asset(&provider, &request(0, [7; 32], Generation(1)), cx)).unwrap(), PackageAssetRead::Pending));
    assert!(matches!(caller.turn(g, |cx| read_original_asset(&provider, &request(2, [7; 32], Generation(1)), cx)).unwrap(), PackageAssetRead::Missing));
    let mut identities = Vec::new();
    for index in 0..2 {
        let loan = caller.turn(g, |cx| read_original_asset(&provider, &request(index, [7; 32], Generation(1)), cx)).unwrap();
        let PackageAssetRead::Ready(source) = loan else { panic!("fixture original asset missing") };
        assert_eq!(source.get(), &bytes);
        assert_eq!(source.get().as_ptr(), provider.source.borrow().get().as_ptr());
        identities.push(source.source_identity());
    }
    assert_eq!(identities[0], identities[1]);
    assert!(caller.turn(g, |cx| read_original_asset(&provider, &request(0, [8; 32], Generation(1)), cx)).is_err());
    assert!(caller.turn(g, |cx| read_original_asset(&provider, &request(0, [7; 32], Generation(2)), cx)).is_err());
    assert!(caller.turn(g, |cx| read_original_asset(&provider, &request(9, [7; 32], Generation(1)), cx)).is_err());
    caller.cancel().cancel_now();
    let before = provider.calls.get();
    assert!(matches!(caller.turn(g, |cx| read_original_asset(&provider, &request(0, [7; 32], Generation(1)), cx)).unwrap(), PackageAssetRead::Pending));
    assert_eq!(provider.calls.get(), before);
    caller.retire(g);
}

/// 🪙️ The finite stock of a scanning caller: its Source birth and every 256-byte turn copy the scan state twice, far beyond one turn grant.
fn scanning_stock(turn: RetainedCloneGrant) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_copy_bytes: 1 << 22, ..turn }
}

#[test]
fn original_asset_scan_matches_independent_sha_and_zip_crc() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("scan.json")).unwrap();
    let g = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    for (index, row) in rows.iter().enumerate() {
        let length = row["length"].as_u64().unwrap() as usize;
        let source = FixtureSource::from_owner((0..length).map(|i| (i % 251) as u8).collect::<Vec<_>>());
        let foreign = FixtureSource::from_owner(source.borrow().get().clone());
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(1000 + index as u64), Generation(1), scanning_stock(g), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
        caller.retain_dispatch().unwrap();
        let mut scan = PackageAssetScan::new();
        let denied = RetainedCloneGrant { maximum_items: 0, ..g };
        assert!(!caller.turn(denied, |cx| scan.advance(source.borrow(), cx)).unwrap());
        assert_eq!(scan.position(), 0);
        assert!(!caller.turn(g, |cx| cx.with_original_work_loan(1, u64::MAX, |same| scan.advance(source.borrow(), same))).unwrap());
        assert!(caller.turn(g, |cx| scan.advance(foreign.borrow(), cx)).is_err());
        let mut complete = false;
        for _ in 0..10_000 {
            if caller.turn(g, |cx| cx.with_original_work_loan(1, u64::MAX, |same| scan.advance(source.borrow(), same))).unwrap() { complete = true; break; }
        }
        assert!(complete);
        let result = caller.turn(g, |cx| scan.checked_result(source.borrow(), cx)).unwrap().unwrap();
        let hex: String = result.sha256.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(hex, row["sha256"].as_str().unwrap());
        assert_eq!(format!("{:08x}", result.crc32), row["crc32"].as_str().unwrap());
        assert_eq!(result.length, length as u32);
        assert!(caller.turn(g, |cx| scan.checked_result(foreign.borrow(), cx)).is_err());
        assert!(caller.turn(g, |cx| scan.replay_chunk(foreign.borrow(), 0, cx, |_, _| panic!("changed source admitted"))).is_err());
        assert!(caller.turn(g, |cx| scan.replay_chunk(source.borrow(), length + 1, cx, |_, _| panic!("invalid offset admitted"))).is_err());
        let mut replayed = Vec::with_capacity(length);
        if length > 0 {
            assert_eq!(caller.turn(denied, |cx| scan.replay_chunk(source.borrow(), 0, cx, |_, _| panic!("denied receiver called"))).unwrap(), None);
            assert_eq!(caller.turn(g, |cx| scan.replay_chunk(source.borrow(), 0, cx, |_, _| Ok(false))).unwrap(), None);
        }
        while replayed.len() < length {
            let offset = replayed.len();
            let step = caller.turn(g, |cx| cx.with_original_work_loan(1, u64::MAX, |same| {
                scan.replay_chunk(source.borrow(), offset, same, |bytes, work| {
                    assert!(bytes.len() <= PACKAGE_ASSET_STEP_BYTES);
                    work.copy(bytes.len(), 1)?;
                    replayed.extend_from_slice(bytes);
                    Ok(true)
                })
            })).unwrap();
            assert_eq!(replayed.len() - offset, step.unwrap_or(0));
        }
        assert_eq!(&replayed, source.borrow().get());
        assert_eq!(caller.turn(g, |cx| scan.replay_chunk(source.borrow(), length, cx, |_, _| panic!("EOF receiver called"))).unwrap(), Some(0));
        caller.cancel().cancel_now();
        assert_eq!(caller.turn(g, |cx| scan.replay_chunk(source.borrow(), 0, cx, |_, _| panic!("cancelled receiver called"))).unwrap(), None);
        assert!(caller.turn(g, |cx| scan.checked_result(source.borrow(), cx)).unwrap().is_none());
        assert!(caller.turn(g, |cx| scan.close(cx)).unwrap());
        caller.retire(g);
    }
}

#[test]
fn cancelled_asset_scan_stops_before_completion_and_retires() {
    let g = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    let source = FixtureSource::from_owner(vec![42; 4097]);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(2000), Generation(1), scanning_stock(g), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    let mut scan = PackageAssetScan::new();
    for position in [0, 0, 256] {
        assert!(!caller.turn(g, |cx| cx.with_original_work_loan(1, u64::MAX, |same| scan.advance(source.borrow(), same))).unwrap());
        assert_eq!(scan.position(), position, "binding, copying and hashing are one work action each");
    }
    caller.cancel().cancel_now();
    assert!(!caller.turn(g, |cx| scan.advance(source.borrow(), cx)).unwrap());
    assert_eq!(scan.position(), 256);
    assert!(caller.turn(g, |cx| scan.checked_result(source.borrow(), cx)).unwrap().is_none());
    assert!(caller.turn(g, |cx| scan.close(cx)).unwrap());
    caller.retire(g);
}

fn archive_reserve(output: &mut ChunkRope, extent: usize, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let (progress, work) = cx.with_original_source_effect(grant, |_, effect| {
        output.prepare_one(extent, effect).map(|step| step.progress())
    })?.expect("fixture archive reservation");
    cx.consume_work(work);
    cx.consume_retained(progress?)?;
    Ok(())
}

#[test]
fn one_original_asset_becomes_a_verified_stored_zip_member() {
    use semio_s_artifact_layout_layout_engine_export_primitives::zip::PackageMember;

    let g = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("scan.json")).unwrap();
    let row = rows.iter().find(|row| row["length"] == 4097).unwrap();
    let source = FixtureSource::from_owner((0..4097).map(|i| (i % 251) as u8).collect::<Vec<_>>());
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(2200), Generation(1), scanning_stock(g), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    let mut output = ChunkRope::new();
    let mut metadata = ZipState::default();
    let mut archive = ZipAssetState::default();
    for kind in [PackageMember::Document, PackageMember::Preflight, PackageMember::Manifest] {
        while !output.has_room(128) {
            caller.turn(g, |cx| archive_reserve(&mut output, 128, cx)).unwrap();
        }
        caller.turn(g, |cx| {
            let mut work = OutputWork::new(cx.retained_grant());
            assert!(zip::begin(&mut metadata, &mut output, kind, &mut work).unwrap());
            assert!(zip::finish(&mut metadata, &mut output, &mut work).unwrap());
            cx.consume_retained(work.receipt())?;
            Ok(())
        }).unwrap();
    }
    let local_offset = output.len;
    let mut member = PackageAssetMember::default();
    let mut entry = None;
    for _ in 0..256 {
        let extent = member.output_extent();
        if extent != 0 && !output.has_room(extent) {
            caller.turn(g, |cx| archive_reserve(&mut output, extent, cx)).unwrap();
            continue;
        }
        entry = caller.turn(g, |cx| cx.with_original_work_loan(1, u64::MAX, |same| {
            member.advance(source.borrow(), &metadata, &mut archive, &mut output, same)
        })).unwrap();
        if entry.is_some() { break; }
    }
    let entry = entry.expect("asset local member");
    assert_eq!(archive.asset_count(), 1);
    assert!(caller.turn(g, |cx| member.close(cx)).unwrap());
    while !output.has_room(512) {
        caller.turn(g, |cx| archive_reserve(&mut output, 512, cx)).unwrap();
    }
    caller.turn(g, |cx| {
        let mut work = OutputWork::new(cx.retained_grant());
        for _ in 0..3 {
            assert!(zip::asset_central_metadata(&mut archive, &metadata, &mut output, &mut work).unwrap());
        }
        assert!(zip::asset_central(&mut archive, entry, &mut output, &mut work).unwrap());
        assert!(zip::asset_end(&mut archive, &mut output, &mut work).unwrap());
        cx.consume_retained(work.receipt())?;
        Ok(())
    }).unwrap();
    let mut wire = vec![0; output.len];
    for (index, chunk) in wire.chunks_mut(512).enumerate() {
        caller.turn(g, |cx| {
            assert!(with_asset_output(cx, |work| output.copy_range(index * 512, chunk, work).map_err(output_error))?.is_some());
            Ok(())
        }).unwrap();
    }
    let name = format!("assets/{}", row["sha256"].as_str().unwrap());
    assert_eq!(&wire[local_offset + 30..local_offset + zip::ASSET_LOCAL_HEADER_BYTES], name.as_bytes());
    let body = local_offset + zip::ASSET_LOCAL_HEADER_BYTES;
    assert_eq!(&wire[body..body + 4097], source.borrow().get().as_slice());
    let crc = u32::from_str_radix(row["crc32"].as_str().unwrap(), 16).unwrap();
    assert_eq!(&wire[body + 4101..body + 4105], &crc.to_le_bytes());
    assert_eq!(&wire[wire.len() - 12..wire.len() - 10], &4u16.to_le_bytes());
    while !output.terminal_is_empty() {
        caller.turn(g, |cx| {
            let grant = cx.retained_grant();
            let (progress, work) = cx.with_original_source_effect(grant, |_, effect| {
                output.close_one(effect).map(|step| step.progress())
            })?.expect("fixture archive retirement");
            cx.consume_work(work);
            cx.consume_retained(progress?)?;
            Ok(())
        }).unwrap();
    }
    caller.retire(g);
}

#[derive(semio_framework_value::RetireOwned)]
struct SegmentedAsset {
    bytes: Vec<u8>,
    truncate_tail: bool,
}

impl ByteReadSource for SegmentedAsset {
    fn byte_len(&self) -> usize { self.bytes.len() }

    fn byte_at(&self, index: usize) -> Option<u8> {
        if self.truncate_tail && index + 1 == self.bytes.len() {
            return None;
        }
        self.bytes.get(index).copied()
    }
}

impl PackageAssetBytes for SegmentedAsset {
    fn copy_asset_step(&self, offset: usize, output: &mut [u8], _: &mut PackageAssetPosition) -> Result<Option<usize>, ValueError> {
        let end = self.bytes.len() - usize::from(self.truncate_tail);
        let source = self.bytes.get(offset..end).ok_or_else(|| ValueError::invariant("package asset short range"))?;
        let count = source.len().min(output.len());
        if count == 0 { return Err(ValueError::invariant("package asset short range")); }
        output[..count].copy_from_slice(&source[..count]);
        Ok(Some(count))
    }
}

#[test]
fn original_asset_member_accepts_segmented_bytes_and_refuses_a_short_range() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("scan.json")).unwrap();
    let row = rows.iter().find(|row| row["length"] == 4097).unwrap();
    let original = (0..4097).map(|i| (i % 251) as u8).collect::<Vec<_>>();
    let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    for truncate_tail in [false, true] {
        let source = FixtureSource::from_owner(SegmentedAsset { bytes: original.clone(), truncate_tail });
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(2240), Generation(1), scanning_stock(grant), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
        caller.retain_dispatch().unwrap();
        let mut scan = PackageAssetScan::new();
        let mut complete = false;
        for _ in 0..128 {
            match caller.turn(grant, |cx| cx.with_original_work_loan(1, u64::MAX, |same| scan.advance(source.borrow(), same))) {
                Ok(true) => { complete = true; break; }
                Ok(false) => {}
                Err(error) => {
                    assert!(truncate_tail, "unexpected range error: {error:?}");
                    assert_eq!(scan.position(), 4096);
                    break;
                }
            }
        }
        assert_eq!(complete, !truncate_tail);
        if complete {
            let digest = caller.turn(grant, |cx| scan.checked_result(source.borrow(), cx)).unwrap().unwrap();
            assert_eq!(format!("{:08x}", digest.crc32), row["crc32"].as_str().unwrap());
            let mut observed = [0; PACKAGE_ASSET_STEP_BYTES];
            let mut wrote = None;
            for _ in 0..4 {
                wrote = caller.turn(grant, |cx| scan.replay_chunk(source.borrow(), 128, cx, |bytes, output| {
                    output.copy(bytes.len(), 1)?;
                    observed.copy_from_slice(bytes);
                    Ok(true)
                })).unwrap();
                if wrote.is_some() { break; }
            }
            assert_eq!(wrote, Some(PACKAGE_ASSET_STEP_BYTES));
            assert_eq!(&observed[..], &original[128..384]);
        }
        assert!(caller.turn(grant, |cx| scan.close(cx)).unwrap());
        caller.retire(grant);
    }
}

#[test]
fn paged_asset_steps_copy_original_bytes_without_flattening() {
    let expected: Vec<u8> = (0..10000).map(|i| (i % 251) as u8).collect();
    let mut pages = semio_framework_value::paged::PagedBytes::<16384>::try_from_slice(&expected).unwrap();
    assert!(pages.asset_read_depth(0).unwrap() > 1);
    let mut position = PackageAssetPosition::default();
    let mut actual = Vec::new();
    while actual.len() < expected.len() {
        let mut output = [0u8; 257];
        let count = pages.copy_asset_step(actual.len(), &mut output, &mut position).unwrap().unwrap();
        assert!(count > 0 && count <= output.len());
        actual.extend_from_slice(&output[..count]);
    }
    assert_eq!(actual, expected);
    assert!(pages.copy_asset_step(expected.len(), &mut [0u8; 1], &mut position).is_err());
    while !pages.cold_retire_page(usize::MAX).unwrap().terminal {}
}
