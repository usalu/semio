//! 🧪️ Clipboard copy and paste laws over the shared neutral fixture.
use semio_os_kernel as protocol;
use semio_plugin::{AppOperationContext, kernel::{ClipboardError, PasteAnchor, PastePlacement}};
use semio_s_artifact_layout_layout_model::Frame;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_editor::clipboard_testkit::{copy, decode, editable_selection, paste};

fn operation(document: &str, seed: &str) -> AppOperationContext {
    AppOperationContext {
        app_instance_id: 1,
        parent_document_id: document.into(),
        operation_id: 1,
        generation: 1,
        canonical_base_revision: [0; 32],
        retained: Default::default(),
        authoring_seed: seed.into(),
    }
}

#[test]
fn copied_frames_keep_content_and_paste_with_fresh_identities() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let ids = fixture["sourceFrames"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let fragment = copy(&document, "page-1", &ids).expect("copy selected frames");
    let packet = decode(&fragment).expect("decode self-contained selection");
    assert_eq!(packet.frames.iter().map(|frame| frame.kind_str()).collect::<Vec<_>>(), ["image", "rect"]);
    assert_eq!(packet.links[0].path, fixture["expectedLink"].as_str().unwrap());
    let contract = &fixture["pasteIdentity"];
    let mut previous = Vec::new();
    for row in contract["rows"].as_array().unwrap() {
        let operation = operation(contract["document"].as_str().unwrap(), row["seed"].as_str().unwrap());
        let target = fixture["pastePage"].as_str().unwrap();
        let paste_ids = |snapshot| {
            let operations = paste(snapshot, target, &fragment, &Default::default(), &operation, None).unwrap();
            let frames = operations.iter().filter_map(|mutation| match mutation {
                LayoutMutation::CreateFrame(create) => Some(create.frame.id().to_owned()),
                _ => None,
            }).collect::<Vec<_>>();
            let link = operations.iter().find_map(|mutation| match mutation {
                LayoutMutation::CreateLink(create) => Some(create.link.id.clone()),
                _ => None,
            }).unwrap();
            (frames, link)
        };
        let (frames, link) = paste_ids(&document);
        assert_eq!(frames, row["frames"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>());
        assert_eq!(link, row["link"].as_str().unwrap());
        let mut unrelated = document.clone();
        unrelated.pages[0].frames.reverse();
        assert_eq!(paste_ids(&unrelated), (frames.clone(), link));
        assert!(frames.iter().all(|id| !previous.contains(id)));
        previous.extend(frames);
    }
    let operation = operation(contract["document"].as_str().unwrap(), contract["rows"][0]["seed"].as_str().unwrap());
    let operations = paste(&document, fixture["pastePage"].as_str().unwrap(), &fragment, &Default::default(), &operation, None).expect("paste");
    let frames: Vec<_> = operations.iter().filter_map(|operation| match operation { LayoutMutation::CreateFrame(create) => Some(&create.frame), _ => None }).collect();
    assert_eq!(frames.len(), fixture["expectedCount"].as_u64().unwrap() as usize);
    assert!(frames.iter().all(|frame| !ids.iter().any(|id| id == frame.id())));
    assert_eq!(frames.iter().map(|frame| frame.kind_str()).collect::<Vec<_>>(), ["image", "rect"]);
    use protocol::{ColdMutation as _, ColdMutationDiff as _};
    let mut result = document.clone();
    for operation in &operations { result = protocol::apply_diff_cold(operation.diff(&result).diff(), &result).expect("paste mutation applies"); }
    assert_eq!(result.pages[0].frames.len(), document.pages[0].frames.len() + 2);
    let image = result.pages[0].frames.iter().find(|frame| frame.id() == frames[0].id()).unwrap();
    let Frame::Image { link_id, .. } = image else { panic!("image frame") };
    assert_eq!(result.links.iter().find(|link| link.id == *link_id).unwrap().path, fixture["expectedLink"].as_str().unwrap());
}

#[test]
fn empty_and_invalid_fragments_are_refused() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    assert!(matches!(copy(&document, "page-1", &[]), Err(ClipboardError::EmptySelection)));
    let mut fragment = copy(&document, "page-1", &["frame-1".into()]).unwrap();
    fragment.dsl_text = "{}".into();
    assert!(decode(&fragment).is_err());
}

#[test]
fn copied_text_threads_and_styles_are_self_contained() {
    use protocol::{ColdMutation as _, ColdMutationDiff as _};
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut second = document.pages[0].frames.iter().find(|frame| frame.id() == "frame-text-1").unwrap().clone();
    let Frame::Text { id, .. } = &mut second else { panic!("text frame") };
    *id = "frame-text-2".into();
    let first = document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-text-1").unwrap();
    let Frame::Text { thread_next, .. } = first else { panic!("text frame") };
    *thread_next = Some("frame-text-2".into());
    document.pages[0].frames.push(second);
    document.stories[0].style_runs.push(semio_s_artifact_layout_layout_model::TextStyleRun { start: 0, end: 5, paragraph_style_id: Some("paragraph.body".into()), character_style_id: None });
    let fragment = copy(&document, "page-1", &["frame-text-1".into(), "frame-text-2".into()]).unwrap();
    let operation = operation("layout-a", "clipboard:17");
    let operations = paste(&document, "page-1", &fragment, &Default::default(), &operation, None).unwrap();
    let mut result = document.clone();
    for operation in &operations { result = protocol::apply_diff_cold(operation.diff(&result).diff(), &result).expect("paste mutation applies"); }
    let first_id = operation.entity_id("frame", "paste-0").unwrap();
    let second_id = operation.entity_id("frame", "paste-1").unwrap();
    let first = result.pages[0].frames.iter().find(|frame| frame.id() == first_id).unwrap();
    let Frame::Text { story_id, thread_next, .. } = first else { panic!("pasted text") };
    assert_eq!(thread_next.as_deref(), Some(second_id.as_str()));
    assert_ne!(story_id, "story-1");
    let story = result.stories.iter().find(|story| story.id == *story_id).unwrap();
    assert_eq!(story.content, "Hello layout");
    assert!(story.style_runs[0].paragraph_style_id.as_deref().is_some_and(|id| id != "paragraph.body" && result.paragraph_styles.iter().any(|style| style.id == id)));
}

#[test]
fn placement_targets_the_invoking_page_and_requested_anchor() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.pages[1].layer_ids.push("target-layer".into());
    document.pages[1].layers.push(semio_s_artifact_layout_layout_model::Layer { id: "target-layer".into(), name: "Target".into(), visible: true, locked: false, object_ids: Vec::new() });
    let fragment = copy(&document, "page-1", &["frame-1".into()]).unwrap();
    let placement = PastePlacement { anchor: PasteAnchor::TopLeft, position: Some([100.0, 200.0, 0.0]) };
    let operations = paste(&document, "page-2", &fragment, &placement, &operation("layout-a", "clipboard:17"), None).unwrap();
    let create = operations.iter().find_map(|operation| match operation { LayoutMutation::CreateFrame(create) => Some(create), _ => None }).unwrap();
    assert_eq!(create.page_id, "page-2");
    assert_eq!((create.frame.bounds().x, create.frame.bounds().y), (100.0, 200.0));
    assert!(copy(&document, "page-2", &["frame-1".into()]).is_err());
}

#[test]
fn placement_matches_the_shared_geometry_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["geometry"].as_array().unwrap() {
        let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
        let frame = document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-1").unwrap();
        let Frame::Rect { bounds, .. } = frame else { panic!("rectangle") };
        bounds.x = row["origin"][0].as_f64().unwrap();
        bounds.y = row["origin"][1].as_f64().unwrap();
        bounds.width = row["size"][0].as_f64().unwrap();
        bounds.height = row["size"][1].as_f64().unwrap();
        let fragment = copy(&document, "page-1", &["frame-1".into()]).unwrap();
        let anchor = match row["anchor"].as_str().unwrap() { "topLeft" => PasteAnchor::TopLeft, "middle" => PasteAnchor::Middle, "original" => PasteAnchor::Original, _ => panic!("unknown anchor") };
        let position = row["position"].as_array().map(|position| [position[0].as_f64().unwrap(), position[1].as_f64().unwrap(), 0.0]);
        let operations = paste(&document, "page-1", &fragment, &PastePlacement { anchor, position }, &operation("layout-a", "clipboard:17"), None).unwrap();
        let create = operations.iter().find_map(|operation| match operation { LayoutMutation::CreateFrame(create) => Some(create), _ => None }).unwrap();
        assert_eq!([create.frame.bounds().x, create.frame.bounds().y], [row["expected"][0].as_f64().unwrap(), row["expected"][1].as_f64().unwrap()]);
    }
}

#[test]
fn cut_fragment_and_removal_share_only_editable_frames() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let frame = document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-1").unwrap();
    let Frame::Rect { locked, .. } = frame else { panic!("rectangle") };
    *locked = Some(true);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let selected = fixture["cutSelection"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let ids = editable_selection(&document, "page-1", &selected).unwrap();
    assert_eq!(ids, fixture["expectedCutIds"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>());
    let packet = decode(&copy(&document, "page-1", &ids).unwrap()).unwrap();
    assert_eq!(packet.frames.iter().map(Frame::id).collect::<Vec<_>>(), ["frame-image-1"]);
    assert!(matches!(editable_selection(&document, "page-1", &["frame-1".into()]), Err(ClipboardError::EmptySelection)));
}

#[test]
fn paste_to_empty_page_creates_one_editable_layer() {
    use protocol::{ColdMutation as _, ColdMutationDiff as _};
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let fragment = copy(&document, "page-1", &["frame-1".into()]).unwrap();
    let operations = paste(&document, "page-2", &fragment, &Default::default(), &operation("layout-a", "clipboard:17"), None).unwrap();
    let mut result = document.clone();
    for operation in &operations { result = protocol::apply_diff_cold(operation.diff(&result).diff(), &result).expect("paste mutation applies"); }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    assert_eq!(result.pages[1].layers.len(), 1);
    assert_eq!(result.pages[1].layers[0].id, fixture["emptyPageLayer"]["id"].as_str().unwrap());
    assert_eq!(result.pages[1].layers[0].name, fixture["emptyPageLayer"]["name"].as_str().unwrap());
    assert!(!result.pages[1].layers[0].locked);
    assert_eq!(result.pages[1].frames.len(), 1);
    assert_eq!(result.pages[1].frames[0].layer_id(), result.pages[1].layers[0].id);
}

