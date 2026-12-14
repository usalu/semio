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
        let mut scene = semio_ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, "[]".into()); scene.raster_sources_json = Some(wire.to_owned());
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
                    assert!(denied.needed_work > 1 && denied.needed_copy > 0 && denied.needed_depth > 0 && denied.needed_items == 2);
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
