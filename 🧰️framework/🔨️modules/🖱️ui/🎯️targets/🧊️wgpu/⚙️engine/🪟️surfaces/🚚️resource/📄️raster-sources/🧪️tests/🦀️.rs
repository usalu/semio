//! 🧪️ Raster source tuples against the actual manifest and indexed page source.
use super::*;
use super::super::paged_checkpoint::{PageFrontier, PagedPageCheckpoint};
use super::super::paged_checkpoint::bank::{CandidateBank, lane::manifest::{ManifestBoundLane, index::IndexedLane}};
use semio_framework_value::{RetainedCloneGrant, effect_fixture::{settled, with_effect}};
use semio_ui_retained_tree::tree::UiDocumentTree;
use semio_ui_scene::SceneDoc;
use semio_ui_world_resources::{with_world_resource_owner, WorldManifestCursor, WorldManifestStep};
use ui_contract::{UiDocumentLeaseHeader, UiNodeId, UiNodeRecord, UiRevision};
use ui_contract::window_resource::{WindowResource, WindowResourcePage, WindowResourceWitness};

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 } }
fn run<T>(g: RetainedCloneGrant, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T { with_effect(g, 1_000_000, &mut None, f) }
fn record(id: u64, key: &str, component: ui_contract::Component, children: &[u64]) -> UiNodeRecord {
    let mut value = semio_framework_value::serde_json::json!({"id":id,"key":key,"children":children,"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{}});
    value["component"] = semio_framework_value::serde_json::to_value(component).unwrap();
    semio_framework_value::serde_json::from_value(value).unwrap()
}
fn container() -> ui_contract::Component { semio_framework_value::serde_json::from_value(semio_framework_value::serde_json::json!({"type":"container","role":"plain"})).unwrap() }

#[test]
fn corpus_matches_serde_over_the_real_manifest_index_and_retires() {
    let corpus: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/🔣️raster-sources-range.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let wire = case["wire"].as_str().unwrap();
    let mut scene = semio_ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, "[]".into()); scene.raster_sources_json = Some(wire.into());
        let scene = scene.split_lanes().0; let kind = semio_ui_scene::Canvas2dSceneLane::RasterSources;
        let owner = with_world_resource_owner("world", kind.body_key(), 0, str::to_owned).unwrap();
        let resource = WindowResource::new("window", &owner, wire).unwrap();
        let page = WindowResourcePage { resource, index: 1 };
        let surface = semio_ui_scene::encode(ui_contract::SurfaceKind::Canvas2d, &scene).unwrap();
        let rows = vec![record(4, "world", ui_contract::Component::Surface(surface), &[5]), record(5, kind.body_key(), container(), &[6]), record(6, &page.key(), container(), &[])];
        let header = UiDocumentLeaseHeader { generation: 2, surface: ui_contract::SurfaceId::try_from("window").unwrap(), revision: UiRevision(3), root: UiNodeId(4), layout_epoch: 0, node_count: rows.len() };
        let mut document = UiDocumentTree::new(header).unwrap(); for row in rows { document.try_upsert_record(row).unwrap(); }
        let reference = scene.lanes.iter().find(|reference| reference.lane == "rasterSources").unwrap();
        let mg = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WorldManifestCursor::birth_copy_bytes().max(WorldManifestCursor::step_copy_bytes()), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let (mut scan, _) = WorldManifestCursor::new(&document, 1, UiNodeId(4), "window", "world", kind, reference, mg).unwrap().unwrap();
        for _ in 0..4096 { if matches!(scan.step(&document, 1, mg).unwrap(), WorldManifestStep::Complete) { break; } }
        assert_eq!(scan.len(), 1);
        let mut manifest = Some(scan);
        let frontier = PageFrontier { window_generation: 1, document_generation: 2, document_revision: 3, surface: 4 };
        let mut checkpoint = PagedPageCheckpoint::new(frontier, WindowResourceWitness::new(resource), page, "window", &owner).unwrap();
        let mut at = 0; while at < wire.len() { at += run(grant(), |effect| checkpoint.append(frontier, &wire[at..], effect)).unwrap().0; }
        run(grant(), |effect| checkpoint.finish(frontier, effect)).unwrap();
        let mut bank = CandidateBank::new(frontier, resource); while checkpoint.ready() { run(grant(), |effect| bank.append(frontier, &mut checkpoint, effect)).unwrap(); }
        let mut segment = None; run(grant(), |effect| bank.transfer(frontier, resource, &mut segment, effect)).unwrap(); let mut segment = segment.unwrap();
        let mut bound = None; run(grant(), |effect| ManifestBoundLane::birth(&mut manifest, &document, 1, &mut bound, effect)).unwrap(); let mut bound = bound.unwrap();
        while bound.stage_demand(&document, 1, &segment).is_err() { run(grant(), |effect| bound.reserve_step(&document, 1, effect)).unwrap(); }
        run(grant(), |effect| bound.stage(&document, 1, &mut segment, effect)).unwrap(); run(grant(), |effect| bound.place_step(&document, 1, effect)).unwrap();
        for _ in 0..4096 { if bound.verified(&document, 1) { break; } run(grant(), |effect| bound.hash_step(&document, 1, effect)).unwrap(); } assert!(bound.verified(&document, 1));
        {
            let mut owner = Some(bound); let mut index = None; run(grant(), |effect| IndexedLane::birth(&mut owner, &document, 1, &mut index, effect)).unwrap(); let mut index = index.unwrap();
            for _ in 0..4096 { if index.ready(&document, 1) { break; } run(grant(), |effect| index.step(&document, 1, effect)).unwrap(); } assert!(index.ready(&document, 1));
            {
                let limits = JsonReadLimits { maximum_bytes: 65536, maximum_allocation_bytes: 65536, maximum_depth: 8, maximum_items: 1024 };
                let mut parser = None;
                assert!(matches!(run(RetainedCloneGrant::default(), |effect| RasterSourcesParser::birth(&index, &document, 1, limits, &mut parser, effect)).unwrap(), RetainedCloneStep::Progress(_)));
                run(grant(), |effect| RasterSourcesParser::birth(&index, &document, 1, limits, &mut parser, effect)).unwrap(); let mut parser = parser.unwrap();
                let mut callback = |_| true; let mut control = NativeDecodeControl::new_retained(&mut callback);
                assert!(run(grant(), |effect| parser.step(&index, &document, 2, &mut control, effect)).is_err());
                assert!(matches!(run(RetainedCloneGrant::default(), |effect| parser.step(&index, &document, 1, &mut control, effect)).unwrap().step, RetainedCloneStep::Progress(_)));
                if case["name"] == "escaped" {
                    for _ in 0..100 { if parser.phase == 4 { break; } run(grant(), |effect| parser.step(&index, &document, 1, &mut control, effect)).unwrap(); }
                    assert_eq!(parser.phase, 4);
                    let phase = parser.phase; let offset = parser.token.as_ref().unwrap().position();
                    let denied = with_effect(grant(), 1, &mut None, |effect| parser.step(&index, &document, 1, &mut control, effect)).unwrap();
                    assert!(matches!(denied.step, RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default()));
                    assert!(denied.needed_work > 1 && denied.needed_copy > 0 && denied.needed_depth > 0 && denied.needed_items == 1);
                    assert_eq!(parser.phase, phase); assert_eq!(parser.token.as_ref().unwrap().position(), offset);
                    for limited in [RetainedCloneGrant { maximum_items: denied.needed_items - 1, ..grant() }, RetainedCloneGrant { maximum_copy_bytes: denied.needed_copy - 1, ..grant() }, RetainedCloneGrant { maximum_depth: denied.needed_depth - 1, ..grant() }] {
                        let turn = run(limited, |effect| parser.step(&index, &document, 1, &mut control, effect)).unwrap();
                        assert!(matches!(turn.step, RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default()));
                        assert_eq!(parser.token.as_ref().unwrap().position(), offset);
                    }
                    let exact = RetainedCloneGrant { maximum_items: denied.needed_items, maximum_copy_bytes: denied.needed_copy, maximum_depth: denied.needed_depth, ..grant() };
                    let started = with_effect(exact, denied.needed_work, &mut None, |effect| parser.step(&index, &document, 1, &mut control, effect)).unwrap();
                    assert!(matches!(started.step, RetainedCloneStep::Progress(progress) if progress.copied_items > 0));
                    let mut budget = denied.needed_work; let mut advanced = false;
                    for _ in 0..20 {
                        let turn = with_effect(grant(), budget, &mut None, |effect| parser.step(&index, &document, 1, &mut control, effect)).unwrap();
                        match turn.step {
                            RetainedCloneStep::Progress(progress) if progress.copied_items == 0 => { assert!(turn.needed_work > budget, "needed={} budget={}", turn.needed_work, budget); budget = turn.needed_work; },
                            _ => { advanced = true; break; },
                        }
                    }
                    assert!(advanced);
                }
                let mut rejection = None;
                for _ in 0..20000 { if parser.complete(&index, &document, 1) { break; } if let Err(error) = run(grant(), |effect| parser.step(&index, &document, 1, &mut control, effect)) { rejection = Some(error.to_string()); break; } }
                let accepted = case["accepted"].as_bool().unwrap(); assert_eq!(rejection.is_none() && parser.complete(&index, &document, 1), accepted, "{} phase={} offset={} error={:?}", case["name"], parser.phase, parser.offset, rejection);
                if accepted {
                    let oracle: Vec<[String; 2]> = semio_framework_value::serde_json::from_str(wire).unwrap(); assert_eq!(parser.len(&index, &document, 1), Some(oracle.len()));
                    for (i, expected) in oracle.iter().enumerate() {
                        let (demand, work) = parser.row_demand(&index, &document, 1, i).unwrap();
                        let (key, uri) = with_effect(grant(), work, &mut None, |effect| { assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand)); assert!(effect.performed(work).unwrap()); parser.row(&index, &document, 1, i).unwrap() }); assert_eq!(key, expected[0]);
                        let source = uri.source(grant()).unwrap(); let mut token = JsonStringTokenCursor::new(uri.start, source.byte_len(), limits, 2, limits.maximum_allocation_bytes).unwrap(); let mut decoded = Vec::new();
                        for _ in 0..10000 { let mut chunk = [0; 64]; let turn = run(grant(), |effect| token.advance(&source, &mut chunk, 64, &mut control, effect)); let step = turn.result.unwrap(); decoded.extend_from_slice(&chunk[..step.written]); if step.complete { break; } }
                        assert_eq!(token.position(), uri.end); assert_eq!(decoded, expected[1].as_bytes());
                    }
                } else { assert!(parser.len(&index, &document, 1).is_none()); }
                parser.cancel(); while !parser.terminal_is_empty() { settled(run(grant(), |effect| parser.close_step(4096, effect))).result.unwrap(); }
            }
            index.cancel(); while !index.terminal_is_empty() { settled(run(grant(), |effect| index.close_step(4096, effect))).result.unwrap(); }
        }
    }
}

#[test]
fn shared_source_ranges_preserve_allocation_and_refuse_escaped_uri() {
    let source = semio_framework_value::SharedUtf8::from(r#"[["a","data:image/png;base64,QQ=="],["b","data:\\/escaped"]]"#);
    let limits = JsonReadLimits { maximum_bytes: 65536, maximum_allocation_bytes: 65536, maximum_depth: 8, maximum_items: 1024 };
    let mut parser = None;
    assert!(matches!(run(RetainedCloneGrant::default(), |effect| RasterSourcesParser::birth_shared(&source, 7, limits, &mut parser, effect)).unwrap(), RetainedCloneStep::Progress(_)));
    run(grant(), |effect| RasterSourcesParser::birth_shared(&source, 7, limits, &mut parser, effect)).unwrap();
    let mut parser = parser.unwrap();
    let mut callback = |_| true; let mut control = NativeDecodeControl::new_retained(&mut callback);
    assert!(run(grant(), |effect| parser.step_shared(&source, 8, &mut control, effect)).is_err());
    for _ in 0..20000 { if parser.complete_shared(&source, 7) { break; } run(grant(), |effect| parser.step_shared(&source, 7, &mut control, effect)).unwrap(); }
    assert_eq!(parser.len_shared(&source, 7), Some(2));
    let (key, uri) = parser.row_shared(&source, 7, 0).unwrap(); assert_eq!(key, "a");
    match uri { SharedRasterUri::Range { source, range } => { assert_eq!(&source[range.clone()], "data:image/png;base64,QQ=="); assert_eq!(source[range].as_ptr(), unsafe { source.as_ptr().add(7) }); }, _ => panic!("expected range") }
    assert!(matches!(parser.row_shared(&source, 7, 1).unwrap().1, SharedRasterUri::Escaped { .. }));
    let other = semio_framework_value::SharedUtf8::from(source.as_str().to_owned()); assert!(!parser.complete_shared(&other, 7));
    parser.cancel(); while !parser.terminal_is_empty() { settled(run(grant(), |effect| parser.close_step(4096, effect))).result.unwrap(); }
}

#[test]
fn shared_source_corpus_matches_neutral_rows() {
    let corpus: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/🔣️raster-sources-range.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let source = semio_framework_value::SharedUtf8::from(case["wire"].as_str().unwrap());
        let limits = JsonReadLimits { maximum_bytes: 65536, maximum_allocation_bytes: 65536, maximum_depth: 8, maximum_items: 1024 };
        let mut parser = None; run(grant(), |effect| RasterSourcesParser::birth_shared(&source, 1, limits, &mut parser, effect)).unwrap();
        let mut parser = parser.unwrap(); let mut callback = |_| true; let mut control = NativeDecodeControl::new_retained(&mut callback);
        let mut refused = false;
        for _ in 0..20000 { if parser.complete_shared(&source, 1) { break; } if run(grant(), |effect| parser.step_shared(&source, 1, &mut control, effect)).is_err() { refused = true; break; } }
        assert_eq!(!refused && parser.complete_shared(&source, 1), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        if !refused {
            let expected = case["rows"].as_array().unwrap(); assert_eq!(parser.len_shared(&source, 1), Some(expected.len()));
            for (index, row) in expected.iter().enumerate() {
                let (demand, work) = parser.row_demand_shared(&source, 1, index).unwrap();
                let (key, uri) = with_effect(grant(), work, &mut None, |effect| { assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand)); assert!(effect.performed(work).unwrap()); parser.row_shared(&source, 1, index).unwrap() });
                assert_eq!(key, row[0].as_str().unwrap());
                let decoded = match uri { SharedRasterUri::Range { source, range } => source[range].to_owned(), SharedRasterUri::Escaped { start, end, decoded_bytes } => { let value: String = semio_framework_value::serde_json::from_str(&source[start..end]).unwrap(); assert_eq!(value.len(), decoded_bytes); value } };
                assert_eq!(decoded, row[1].as_str().unwrap());
            }
        }
        parser.cancel(); while !parser.terminal_is_empty() { settled(run(grant(), |effect| parser.close_step(4096, effect))).result.unwrap(); }
    }
}

#[test]
fn mounted_roster_keeps_paid_backing_until_parser_and_source_retire() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️mounted-roster.json")).unwrap();
    let source = semio_framework_value::SharedUtf8::from(fixture["wire"].as_str().unwrap());
    let replacement = semio_framework_value::SharedUtf8::from(fixture["replacement"].as_str().unwrap());
    let limits = JsonReadLimits { maximum_bytes: 65536, maximum_allocation_bytes: 65536, maximum_depth: 8, maximum_items: 1024 };
    assert!(std::mem::size_of::<MountedRasterRoster>() < 128);
    let mut roster = MountedRasterRoster::default();
    assert!(matches!(run(RetainedCloneGrant::default(), |effect| roster.birth_step(&source, 3, limits, effect)).unwrap().step, RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default()));
    for _ in 0..8 { if roster.is_born() { break; } run(grant(), |effect| roster.birth_step(&source, 3, limits, effect)).unwrap(); }
    assert!(roster.is_born()); assert!(!roster.matches(&replacement, 3)); assert!(!roster.matches(&source, 4));
    let mut callback = |_| true; let mut control = NativeDecodeControl::new_retained(&mut callback);
    assert!(run(grant(), |effect| roster.step(&replacement, 3, &mut control, effect)).is_err());
    let mut quoted=false; for _ in 0..100 { let turn=with_effect(grant(),1,&mut None,|effect|roster.step(&source,3,&mut control,effect)).unwrap(); if turn.needed_work>0 { assert!(turn.needed_items>0 && turn.needed_copy>0 && turn.needed_depth>0); quoted=true; break; } run(grant(),|effect|roster.step(&source,3,&mut control,effect)).unwrap(); } assert!(quoted);
    for _ in 0..20000 { if roster.complete(&source, 3) { break; } run(grant(), |effect| roster.step(&source, 3, &mut control, effect)).unwrap(); }
    let expected = fixture["rows"].as_array().unwrap(); assert_eq!(roster.len(&source, 3), Some(expected.len()));
    for (index, row) in expected.iter().enumerate() { let (demand, work)=roster.row_demand(&source,3,index).unwrap(); let (id,uri)=with_effect(grant(),work,&mut None,|effect|{assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand));assert!(effect.performed(work).unwrap());roster.row(&source,3,index).unwrap()}); assert_eq!(id,row[0].as_str().unwrap()); match uri { SharedRasterUri::Range { source, range } => assert_eq!(&source[range], row[1].as_str().unwrap()), SharedRasterUri::Escaped { .. } => assert_eq!(row[0],"b") } }
    roster.cancel(); assert!(matches!(settled(run(RetainedCloneGrant::default(), |effect| roster.close_step(4096, effect))).result.unwrap(), RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default()));
    for _ in 0..10000 { if roster.terminal_is_empty() { break; } let demand=roster.close_demand(4096).unwrap(); let work=roster.close_work_demand(4096).unwrap(); settled(with_effect(grant(),work,&mut None,|effect|{assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)); roster.close_step(4096,effect)})).result.unwrap(); }
    assert!(roster.terminal_is_empty());
    for _ in 0..8 { if roster.is_born() { break; } run(grant(), |effect| roster.birth_step(&replacement, 4, limits, effect)).unwrap(); } assert!(roster.matches(&replacement,4));
    roster.cancel(); for _ in 0..10000 { if roster.terminal_is_empty() { break; } settled(run(grant(), |effect| roster.close_step(4096,effect))).result.unwrap(); } assert!(roster.terminal_is_empty());
}

#[test]
fn mounted_roster_cancels_each_backing_birth_phase() {
    let source=semio_framework_value::SharedUtf8::from("[]");let limits=JsonReadLimits { maximum_bytes: 4096, maximum_allocation_bytes: 4096, maximum_depth: 8, maximum_items: 32 };
    for turns in 1..=3 {
        let mut roster=MountedRasterRoster::default();for _ in 0..turns { run(grant(),|effect|roster.birth_step(&source,1,limits,effect)).unwrap(); }
        assert!(!roster.is_born());assert!(!roster.terminal_is_empty());roster.cancel();
        for _ in 0..10000 { if roster.terminal_is_empty() { break; } let demand=roster.close_demand(4096).unwrap();let work=roster.close_work_demand(4096).unwrap();let exact=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:demand.copy_bytes, maximum_capacity_bytes:demand.capacity_bytes, maximum_release_bytes:demand.release_bytes, maximum_depth:demand.depth }; settled(with_effect(exact,work,&mut None,|effect|roster.close_step(4096,effect))).result.unwrap(); }
        assert!(roster.terminal_is_empty());
        run(grant(),|effect|roster.birth_step(&source,2,limits,effect)).unwrap();roster.cancel();settled(run(grant(),|effect|roster.close_step(4096,effect))).result.unwrap();assert!(roster.terminal_is_empty());
    }
}

#[test]
fn token_and_metadata_publish_on_separate_one_item_turns() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️mounted-roster.json")).unwrap();
    let wire = fixture["wire"].as_str().unwrap();
    let expected: Vec<Vec<String>> = semio_framework_value::serde_json::from_str(wire).unwrap();
    let source = semio_framework_value::SharedUtf8::from(wire);
    let limits = JsonReadLimits { maximum_bytes: 65536, maximum_allocation_bytes: 65536, maximum_depth: 8, maximum_items: 1024 };
    let mut slot = None;
    run(grant(), |effect| RasterSourcesParser::birth_shared(&source, 7, limits, &mut slot, effect)).unwrap();
    let mut parser = slot.unwrap();
    let mut accepted = |_| true;
    let mut control = NativeDecodeControl::new_retained(&mut accepted);
    let one = RetainedCloneGrant { maximum_items: 1, ..grant() };
    for _ in 0..50000 {
        if parser.complete_shared(&source, 7) { break; }
        let turn = run(one, |effect| parser.step_shared(&source, 7, &mut control, effect)).unwrap();
        assert!(turn.step.progress().copied_items <= 1);
    }
    assert_eq!(parser.len_shared(&source, 7), Some(expected.len()));
    for (index, row) in expected.iter().enumerate() {
        let (key, uri) = parser.row_shared(&source, 7, index).unwrap();
        assert_eq!(key, row[0]);
        let decoded = match uri { SharedRasterUri::Range { source, range } => source[range].to_owned(), SharedRasterUri::Escaped { start, end, .. } => semio_framework_value::serde_json::from_str(&source[start..end]).unwrap() };
        assert_eq!(decoded, row[1]);
    }
    parser.cancel();
    for _ in 0..10000 { if parser.terminal_is_empty() { break; } settled(run(grant(), |effect| parser.close_step(4096, effect))).result.unwrap(); }
    assert!(parser.terminal_is_empty());
}
