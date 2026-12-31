use super::*;
use super::super::*;
use semio_framework_value::effect_fixture::{settled, with_effect};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use ui_contract::window_resource::WindowResource;
fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 } }
fn run<T>(grant: RetainedCloneGrant, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T { with_effect(grant, 1_000_000, &mut None, f) }
fn retire_bytes(bytes: Bytes) { let mut owner = ControlledRetirement::retain(bytes); for _ in 0..100_000 { if owner.terminal_is_empty() { return; } settled(run(grant(), |effect| owner.step(4096, effect))).result.unwrap(); } panic!("byte retirement stalled") }

fn scanner(window: &str, surface: &str) -> ContentFrameScanner { run(grant(), |effect| ContentFrameScanner::new(frontier(), window, surface, effect)).unwrap().unwrap().0 }

fn frontier() -> PageFrontier { PageFrontier { window_generation: 1, document_generation: 2, document_revision: 3, surface: 4 } }

#[test]
fn fixture_frames_are_bounded_scoped_and_recoverable() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
    let frame = fixture["frame"].as_str().unwrap();
    let window = fixture["window"].as_str().unwrap();
    let surface = fixture["surface"].as_str().unwrap();
    let expected = WindowResource::parse_request_key(fixture["resource"].as_str().unwrap()).unwrap();
    let mut scan = scanner(window, surface);
    let stale = PageFrontier { document_generation: 9, ..frontier() };
    assert!(run(grant(), |effect| scan.step(stale, frame, effect)).is_err());
    assert!(matches!(run(RetainedCloneGrant::default(), |effect| scan.step(frontier(), frame, effect)).unwrap(), (0, ContentFrameStep::Pending, _)));
    let mut remaining = frame;
    let page = loop {
        let (used, event, _) = run(grant(), |effect| scan.step(frontier(), remaining, effect)).unwrap();
        remaining = &remaining[used..];
        if let ContentFrameStep::Page(page) = event { break page; }
    };
    assert_eq!(page.resource, expected);
    assert_eq!(remaining, fixture["payload"].as_str().unwrap());
    assert!(run(grant(), |effect| scan.step(stale, remaining, effect)).is_err());
    let mut wrong = scanner("other", surface);
    let mut other = frame;
    assert!(loop { match run(grant(), |effect| wrong.step(frontier(), other, effect)) { Err(_) => break true, Ok((used, _, _)) if used > 0 => other = &other[used..], _ => break false } });
    let mut checkpoint = PagedPageCheckpoint::new(frontier(), WindowResourceWitness::new(expected), page, window, &format!("{surface}/{}", ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY)).unwrap();
    assert_eq!(run(RetainedCloneGrant::default(), |effect| scan.append(frontier(), remaining, &mut checkpoint, effect)).unwrap().0, 0);
    for _ in 0..100_000 {
        if remaining.is_empty() { break; }
        let one = remaining.chars().next().unwrap().len_utf8();
        let (used, _) = run(grant(), |effect| scan.append(frontier(), &remaining[..one], &mut checkpoint, effect)).unwrap();
        remaining = &remaining[used..];
    }
    assert!(remaining.is_empty());
    assert!(matches!(run(grant(), |effect| scan.step(frontier(), remaining, effect)).unwrap().1, ContentFrameStep::Pending));
    assert!(matches!(run(grant(), |effect| scan.finish_page(frontier(), &mut checkpoint, effect)).unwrap().0, ContentFrameStep::Pending));
    assert!(matches!(run(grant(), |effect| scan.finish_page(frontier(), &mut checkpoint, effect)).unwrap().0, ContentFrameStep::End));
    let (bytes, _, _) = checkpoint.take(frontier(), grant()).unwrap();
    assert_eq!(bytes.iter().collect::<Vec<_>>(), fixture["payload"].as_str().unwrap().as_bytes());
    retire_bytes(bytes);
    let mut gone = fixture["gone"].as_str().unwrap();
    loop {
        let (used, event, _) = run(grant(), |effect| scan.step(frontier(), gone, effect)).unwrap();
        gone = &gone[used..];
        if let ContentFrameStep::Gone(resource) = event { assert_eq!(resource, expected); break; }
    }
    assert!(gone.is_empty());
    assert!(scan.finish(frontier()).is_ok());
}

#[test]
fn equal_image_names_stay_in_their_exact_window_owner() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
    assert_eq!(fixture["imageId"], fixture["second"]["imageId"]);
    let surface = fixture["surface"].as_str().unwrap();
    let first = fixture["frame"].as_str().unwrap();
    let second = fixture["second"]["frame"].as_str().unwrap();
    let mut cross = scanner(fixture["window"].as_str().unwrap(), surface);
    let mut foreign = second;
    assert!(loop { match run(grant(), |effect| cross.step(frontier(), foreign, effect)) { Err(_) => break true, Ok((used, _, _)) if used > 0 => foreign = &foreign[used..], _ => break false } });
    for (window, frame) in [(fixture["window"].as_str().unwrap(), first), (fixture["second"]["window"].as_str().unwrap(), second)] {
        let mut scan = scanner(window, surface);
        let mut rest = frame;
        loop {
            let (used, event, _) = run(grant(), |effect| scan.step(frontier(), rest, effect)).unwrap();
            rest = &rest[used..];
            if let ContentFrameStep::Page(page) = event {
                assert_eq!(page.resource.owner, WindowResource::owner_digest(window, &format!("{surface}/{}", ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY)));
                break;
            }
        }
    }
}

#[test]
fn malformed_and_truncated_frames_are_refused() {
    let mut scan = scanner("window-a", "world");
    for byte in "bad 3\n".chars() {
        let mut buf = [0; 4];
        let result = run(grant(), |effect| scan.step(frontier(), byte.encode_utf8(&mut buf), effect));
        if byte == '\n' { assert!(result.is_err()); } else { assert!(result.is_ok()); }
    }
    assert!(scan.finish(frontier()).is_err());
    let mut partial = scanner("window-a", "world");
    run(grant(), |effect| partial.step(frontier(), "x", effect)).unwrap();
    assert!(partial.finish(frontier()).is_err());
}

#[test]
fn retained_content_carrier_reaches_verified_page_custody() {
    use ui_contract::{Component, UiNodeId, UiNodeRecord};
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
    let scene = semio_ui_scene::World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into());
    let surface = semio_ui_scene::encode(ui_contract::SurfaceKind::World3d, &scene).unwrap();
    let record = |id, key: &str, component: Component, children: &[u64]| -> UiNodeRecord {
        let mut row = semio_framework_value::serde_json::json!({"id":id,"key":key,"children":children,"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{}});
        row["component"] = semio_framework_value::serde_json::to_value(component).unwrap();
        semio_framework_value::serde_json::from_value(row).unwrap()
    };
    let container: Component = semio_framework_value::serde_json::from_value(semio_framework_value::serde_json::json!({"type":"container","role":"plain"})).unwrap();
    let text: Component = semio_framework_value::serde_json::from_value(semio_framework_value::serde_json::json!({"type":"text","value":fixture["frame"]})).unwrap();
    let header = ui_contract::UiDocumentLeaseHeader { generation: 2, surface: ui_contract::SurfaceId::try_from("body-a").unwrap(), revision: ui_contract::UiRevision(3), root: UiNodeId(4), layout_epoch: 0, node_count: 3 };
    let mut document = UiDocumentTree::new(header).unwrap();
    for row in [record(4, "world", Component::Surface(surface), &[5]), record(5, ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY, container, &[6]), record(6, "leaf", text, &[])] { document.try_upsert_record(row).unwrap(); }
    let (cursor, _) = WorldResourceTextCursor::new_content(&document, UiNodeId(4), UiNodeId(5), grant()).unwrap().unwrap();
    let mut cursor = Some(cursor);
    let mut reader = None;
    assert!(run(RetainedCloneGrant::default(), |effect| ContentCarrierReader::birth(frontier(), "window-a", "world", &document, &mut cursor, &mut reader, effect)).unwrap().is_none());
    assert!(cursor.is_some() && reader.is_none());
    assert!(run(grant(), |effect| ContentCarrierReader::birth(frontier(), "window-a", "wrong-surface", &document, &mut cursor, &mut reader, effect)).is_err());
    assert!(cursor.is_some() && reader.is_none());
    assert!(run(grant(), |effect| ContentCarrierReader::birth(frontier(), "window-a", "world", &document, &mut cursor, &mut reader, effect)).unwrap().is_some());
    assert!(cursor.is_none());
    let mut bank = None;
    assert!(run(grant(), |effect| reader.as_mut().unwrap().advance(frontier(), "wrong-window", &document, effect)).is_err());
    let mut finished = false;
    for _ in 0..100_000 {
        let (event, _) = run(grant(), |effect| reader.as_mut().unwrap().advance(frontier(), "window-a", &document, effect)).unwrap();
        match event {
            ContentFrameStep::Page(page) => {
                bank = Some(super::super::bank::CandidateBank::new(frontier(), page.resource));
                assert!(run(RetainedCloneGrant::default(), |effect| reader.as_mut().unwrap().open_page(frontier(), &mut bank, "window-a", "world/framework.scene.content", effect)).unwrap().is_none());
                assert!(bank.is_some());
                assert!(run(grant(), |effect| reader.as_mut().unwrap().open_page(frontier(), &mut bank, "window-b", "world/framework.scene.content", effect)).is_err());
                assert!(bank.is_some());
                assert!(run(grant(), |effect| reader.as_mut().unwrap().open_page(frontier(), &mut bank, "window-a", "world/framework.scene.content", effect)).unwrap().is_some());
                assert!(bank.is_none());
            },
            ContentFrameStep::End => {
                assert!(run(grant(), |effect| reader.as_mut().unwrap().advance(frontier(), "wrong-window", &document, effect)).is_err());
                let stale = PageFrontier { document_revision: 99, ..frontier() };
                assert!(run(grant(), |effect| reader.as_mut().unwrap().deposit(stale, &mut bank, effect)).is_err());
                assert!(matches!(run(RetainedCloneGrant::default(), |effect| reader.as_mut().unwrap().deposit(frontier(), &mut bank, effect)).unwrap(), RetainedCloneStep::Progress(_)));
                assert!(bank.is_none());
                let same = WindowResource::parse_request_key(fixture["resource"].as_str().unwrap()).unwrap();
                let mut competing = Some(super::super::bank::CandidateBank::new(frontier(), same));
                assert!(run(grant(), |effect| reader.as_mut().unwrap().deposit(frontier(), &mut competing, effect)).is_err());
                competing.as_mut().unwrap().cancel();
                for _ in 0..100_000 {
                    if competing.as_ref().unwrap().terminal_is_empty() { break; }
                    settled(run(grant(), |effect| competing.as_mut().unwrap().close_step(4096, effect))).result.unwrap();
                }
                assert!(competing.as_ref().unwrap().terminal_is_empty());
                for _ in 0..100_000 {
                    if matches!(run(grant(), |effect| reader.as_mut().unwrap().deposit(frontier(), &mut bank, effect)).unwrap(), RetainedCloneStep::Complete(_)) { break; }
                }
                assert_eq!(bank.as_ref().unwrap().page(0).unwrap().iter().collect::<Vec<_>>(), fixture["payload"].as_str().unwrap().as_bytes());
            },
            ContentFrameStep::CarrierEnd => { finished = true; break; },
            _ => {}
        }
    }
    assert!(finished);
    assert!(run(grant(), |effect| ContentCarrierReader::close(&mut reader, effect)).unwrap().is_some());
    assert!(reader.is_none());
    let mut bank = bank.unwrap();
    bank.cancel();
    for _ in 0..100_000 {
        if bank.terminal_is_empty() { break; }
        settled(run(grant(), |effect| bank.close_step(4096, effect))).result.unwrap();
    }
    assert!(bank.terminal_is_empty());

    let (cursor, _) = WorldResourceTextCursor::new_content(&document, UiNodeId(4), UiNodeId(5), grant()).unwrap().unwrap();
    let mut cursor = Some(cursor);
    let mut reader = None;
    run(grant(), |effect| ContentCarrierReader::birth(frontier(), "window-a", "world", &document, &mut cursor, &mut reader, effect)).unwrap().unwrap();
    let page = loop {
        let (event, _) = run(grant(), |effect| reader.as_mut().unwrap().advance(frontier(), "window-a", &document, effect)).unwrap();
        if let ContentFrameStep::Page(page) = event { break page; }
    };
    let mut bank = Some(super::super::bank::CandidateBank::new(frontier(), page.resource));
    run(grant(), |effect| reader.as_mut().unwrap().open_page(frontier(), &mut bank, "window-a", "world/framework.scene.content", effect)).unwrap().unwrap();
    assert!(bank.is_none());
    for _ in 0..100_000 {
        if reader.as_ref().unwrap().checkpoint.as_ref().unwrap().len() > 0 { break; }
        run(grant(), |effect| reader.as_mut().unwrap().advance(frontier(), "window-a", &document, effect)).unwrap();
    }
    assert!(reader.as_ref().unwrap().checkpoint.as_ref().unwrap().len() > 0);
    assert!(run(grant(), |effect| ContentCarrierReader::close(&mut reader, effect)).is_err());
    assert!(run(RetainedCloneGrant::default(), |effect| reader.as_mut().unwrap().cancel(frontier(), effect)).unwrap().is_none());
    assert!(run(grant(), |effect| reader.as_mut().unwrap().cancel(frontier(), effect)).unwrap().is_some());
    assert!(run(grant(), |effect| ContentCarrierReader::close(&mut reader, effect)).unwrap().is_none());
    for _ in 0..100_000 {
        if reader.as_ref().unwrap().checkpoint.as_ref().unwrap().terminal_is_empty() { break; }
        let poll = run(grant(), |effect| reader.as_mut().unwrap().close_page_step(4096, effect)).unwrap().unwrap();
        settled(poll).result.unwrap();
    }
    assert!(run(grant(), |effect| ContentCarrierReader::close(&mut reader, effect)).unwrap().is_none());
    for _ in 0..100_000 {
        if reader.as_ref().unwrap().bank.as_ref().unwrap().terminal_is_empty() { break; }
        let poll = run(grant(), |effect| reader.as_mut().unwrap().close_bank_step(4096, effect)).unwrap().unwrap();
        settled(poll).result.unwrap();
    }
    assert!(run(grant(), |effect| ContentCarrierReader::close(&mut reader, effect)).unwrap().is_some());
}

#[test]
fn cancellation_closes_the_original_partial_page() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
    let mut scan = scanner("window-a", "world");
    let mut input = fixture["frame"].as_str().unwrap();
    let page = loop {
        let (used, event, _) = run(grant(), |effect| scan.step(frontier(), input, effect)).unwrap();
        input = &input[used..];
        if let ContentFrameStep::Page(page) = event { break page; }
    };
    let mut checkpoint = PagedPageCheckpoint::new(frontier(), WindowResourceWitness::new(page.resource), page, "window-a", "world/framework.scene.content").unwrap();
    for _ in 0..100 {
        let (used, _) = run(grant(), |effect| scan.append(frontier(), &input[..1], &mut checkpoint, effect)).unwrap();
        if used != 0 { break; }
    }
    assert!(checkpoint.len() > 0);
    let stale = PageFrontier { document_revision: 99, ..frontier() };
    assert!(run(grant(), |effect| scan.cancel(stale, Some(&mut checkpoint), effect)).is_err());
    assert!(run(RetainedCloneGrant::default(), |effect| scan.cancel(frontier(), Some(&mut checkpoint), effect)).unwrap().is_none());
    assert!(run(grant(), |effect| scan.cancel(frontier(), Some(&mut checkpoint), effect)).unwrap().is_some());
    assert!(run(grant(), |effect| scan.append(frontier(), input, &mut checkpoint, effect)).is_err());
    for _ in 0..100_000 {
        if checkpoint.terminal_is_empty() { break; }
        settled(run(grant(), |effect| checkpoint.close_step(4096, effect))).result.unwrap();
    }
    assert!(checkpoint.terminal_is_empty());
}

#[test]
fn replacement_requires_a_new_document_frontier() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
    let replacement = &fixture["replacement"];
    assert_eq!(fixture["imageId"], replacement["imageId"]);
    assert_ne!(fixture["resource"], replacement["resource"]);
    let mut previous = scanner("window-a", "world");
    let next = PageFrontier { document_revision: frontier().document_revision + 1, ..frontier() };
    let frame = replacement["frame"].as_str().unwrap();
    assert!(run(grant(), |effect| previous.step(next, frame, effect)).is_err());
    let mut fresh = run(grant(), |effect| ContentFrameScanner::new(next, "window-a", "world", effect)).unwrap().unwrap().0;
    let mut remaining = frame;
    loop {
        let (used, event, _) = run(grant(), |effect| fresh.step(next, remaining, effect)).unwrap();
        remaining = &remaining[used..];
        if let ContentFrameStep::Page(page) = event { assert_eq!(page.resource, WindowResource::parse_request_key(replacement["resource"].as_str().unwrap()).unwrap()); break; }
    }
}
