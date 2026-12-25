use semio_os_kernel as store;
use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _};
use crate::text::bridge_decode_pair;
use super::*;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds, LayoutRect, TextStory};
use protocol::{ColdMutation, Mutation, ColdMutationDiff, MutationDiff, SemanticMutation};

const SAMPLE: &str = r#"{"schema":"layout.layout","name":"t","grid":{"baselineGrid":12,"baselineOffset":0,"snapToBaseline":true},"paragraphStyles":[],"characterStyles":[],"stories":[{"id":"story-1","content":"Hello","styleRuns":[]}],"links":[{"id":"link-1","path":"a.png","hash":"h","width":10,"height":10,"dpi":300}],"parentPages":[],"spreads":[{"id":"s","name":"Spread","pageIds":["page-1"]}],"pages":[{"id":"page-1","name":"P","spreadId":"s","width":200,"height":200,"margins":{"top":0,"right":0,"bottom":0,"left":0},"columns":{"count":1,"gutter":0},"guides":[],"layerIds":["layer-1"],"layers":[{"id":"layer-1","name":"Content","visible":true,"locked":false,"objectIds":["frame-1"]}],"frames":[{"id":"frame-1","layerId":"layer-1","kind":"rect","bounds":{"x":10,"y":10,"w":40,"h":40,"rotation":0},"fill":[1,1,1,1]}],"overrides":[]}],"printTarget":null}"#;

fn sample_doc() -> LayoutSnapshot {
    semio_framework_pack_json::from_json_str(SAMPLE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("sample doc")
}

fn new_rect(id: &str) -> Frame {
    Frame::Rect { id: id.into(), layer_id: "layer-1".into(), bounds: LayoutBounds { x: 0.0, y: 0.0, width: 20.0, height: 20.0, rotation: 0.0 }, locked: None, visible: None, fill: Some([0.1, 0.2, 0.3, 1.0]), stroke: None }
}

fn new_text(id: &str) -> Frame {
    Frame::Text {
        id: id.into(),
        layer_id: "layer-1".into(),
        bounds: LayoutBounds { x: 0.0, y: 0.0, width: 20.0, height: 20.0, rotation: 0.0 },
        locked: None,
        visible: None,
        story_id: "story-1".into(),
        thread_next: None,
        columns: 1,
        inset: LayoutRect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 },
        wrap_mode: "box".into(),
        vertical_align: None,
    }
}

fn round_trip(doc: &LayoutSnapshot, operation: &LayoutMutation) -> LayoutSnapshot {
    let forward = protocol::apply_diff_cold(operation.diff(doc).diff(), doc).expect("valid mutation diff");
    let backs = operation.inverse(doc).expect("valid retained mutation inverse fixture");
    let mut restored = forward.clone();
    for back in backs.iter().rev() {
        restored = protocol::apply_diff_cold(back.diff(&restored).diff(), &restored).expect("valid mutation diff");
    }
    assert_eq!(&restored, doc, "inverse must restore the pre-operation document");
    forward
}

//#region ✏️🖨️🧾document-scalars
#[semio_framework_async_macros::async_test]
async fn document_scalar_mutations_round_trip() {
    let doc = sample_doc();
    let renamed = round_trip(&doc, &LayoutMutation::RenameLayout(semio_s_artifact_layout_layout_mutations_content::rename_layout::RenameLayout { new_name: "Renamed".into() }));
    assert_eq!(renamed.name, "Renamed");

    let with_target = round_trip(&doc, &LayoutMutation::ChangePrintTarget(semio_s_artifact_layout_layout_mutations_content::change_print_target::ChangePrintTarget { new_print_target: Some("cmyk".into()) }));
    assert_eq!(with_target.print_target.as_deref(), Some("cmyk"));
    let cleared = round_trip(&with_target, &LayoutMutation::ChangePrintTarget(semio_s_artifact_layout_layout_mutations_content::change_print_target::ChangePrintTarget { new_print_target: None }));
    assert!(cleared.print_target.is_none());

    let with_fields = round_trip(&doc, &LayoutMutation::ChangeDataFields(semio_s_artifact_layout_layout_mutations_content::change_data_fields::ChangeDataFields { new_fields: Some(semio_framework_value_dictionary::QuestionDictionary{entries:vec![semio_framework_value_dictionary::QuestionDictionaryEntry{question_id:"key".into(),value:semio_framework_value::DslValue::String("value".into())}]}) }));
    assert_eq!(with_fields.data_fields,Some(semio_framework_value_dictionary::QuestionDictionary{entries:vec![semio_framework_value_dictionary::QuestionDictionaryEntry{question_id:"key".into(),value:semio_framework_value::DslValue::String("value".into())}]}));
    let cleared_fields = round_trip(&with_fields, &LayoutMutation::ChangeDataFields(semio_s_artifact_layout_layout_mutations_content::change_data_fields::ChangeDataFields { new_fields: None }));
    assert!(cleared_fields.data_fields.is_none());
}
//#endregion ✏️🖨️🧾document-scalars

//#region 📄pages
#[semio_framework_async_macros::async_test]
async fn pages_create_rename_resize_delete_round_trip() {
    let doc = sample_doc();
    let mut page_2 = doc.pages[0].clone();
    page_2.id = "page-2".into();
    page_2.frames.clear();
    for layer in &mut page_2.layers { layer.object_ids.clear(); }
    let create = LayoutMutation::CreatePage(semio_s_artifact_layout_layout_mutations_content::create_page::CreatePage { page: page_2, index: Some(1) });
    let with_page = round_trip(&doc, &create);
    assert_eq!(with_page.pages.len(), 2);

    let rename = LayoutMutation::RenamePage(semio_s_artifact_layout_layout_mutations_content::rename_page::RenamePage { id: "page-1".into(), new_name: "Renamed".into() });
    let renamed = round_trip(&with_page, &rename);
    assert_eq!(renamed.pages.iter().find(|page| page.id == "page-1").unwrap().name, "Renamed");

    let width = LayoutMutation::ChangePageWidth(semio_s_artifact_layout_layout_mutations_content::change_page_width::ChangePageWidth { id: "page-1".into(), new_width: 300.0 });
    let widened = round_trip(&renamed, &width);
    assert_eq!(widened.pages[0].width, 300.0);

    let height = LayoutMutation::ChangePageHeight(semio_s_artifact_layout_layout_mutations_content::change_page_height::ChangePageHeight { id: "page-1".into(), new_height: 400.0 });
    let heightened = round_trip(&widened, &height);
    assert_eq!(heightened.pages[0].height, 400.0);

    let margins = LayoutMutation::UpdatePageMargins(semio_s_artifact_layout_layout_mutations_content::update_page_margins::UpdatePageMargins { id: "page-1".into(), top: 1.0, right: 2.0, bottom: 3.0, left: 4.0 });
    let with_margins = round_trip(&heightened, &margins);
    assert_eq!((with_margins.pages[0].margins.top, with_margins.pages[0].margins.left), (1.0, 4.0));

    let columns = LayoutMutation::UpdatePageColumns(semio_s_artifact_layout_layout_mutations_content::update_page_columns::UpdatePageColumns { id: "page-1".into(), count: 3, gutter: 12.0 });
    let with_columns = round_trip(&with_margins, &columns);
    assert_eq!((with_columns.pages[0].columns.count, with_columns.pages[0].columns.gutter), (3, 12.0));

    let delete = LayoutMutation::DeletePage(semio_s_artifact_layout_layout_mutations_content::delete_page::DeletePage { id: "page-2".into() });
    let deleted = round_trip(&with_columns, &delete);
    assert_eq!(deleted.pages.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn reorder_pages_round_trips() {
    let mut doc = sample_doc();
    let mut page_2 = doc.pages[0].clone();
    page_2.id = "page-2".into();
    page_2.frames.clear();
    for layer in &mut page_2.layers { layer.object_ids.clear(); }
    let mut page_3 = doc.pages[0].clone();
    page_3.id = "page-3".into();
    page_3.frames.clear();
    for layer in &mut page_3.layers { layer.object_ids.clear(); }
    doc.pages = vec![doc.pages[0].clone(), page_2, page_3];
    doc.spreads[0].page_ids = doc.pages.iter().map(|page| page.id.clone()).collect();
    let reorder = LayoutMutation::ReorderPages(semio_s_artifact_layout_layout_mutations_content::reorder_pages::ReorderPages { id: "page-1".into(), to_index: 2 });
    let reordered = round_trip(&doc, &reorder);
    assert_eq!(reordered.pages.iter().map(|page| page.id.clone()).collect::<Vec<_>>(), vec!["page-2", "page-3", "page-1"]);
}

#[semio_framework_async_macros::async_test]
async fn delete_page_of_a_missing_id_has_an_empty_inverse() {
    let doc = sample_doc();
    let delete = LayoutMutation::DeletePage(semio_s_artifact_layout_layout_mutations_content::delete_page::DeletePage { id: "no-page".into() });
    assert!(delete.inverse(&doc).expect("valid retained mutation inverse fixture").is_empty());
}
//#endregion 📄pages

//#region 📖stories / 🔗links
#[semio_framework_async_macros::async_test]
async fn stories_create_edit_delete_round_trip() {
    let doc = sample_doc();
    let create = LayoutMutation::CreateStory(semio_s_artifact_layout_layout_mutations_content::create_story::CreateStory { story: TextStory { id: "story-2".into(), content: "New".into(), style_runs: Vec::new() }, index: Some(1) });
    let with_story = round_trip(&doc, &create);
    assert_eq!(with_story.stories.len(), 2);

    let edit = LayoutMutation::EditStory(semio_s_artifact_layout_layout_mutations_content::edit_story::EditStory { id: "story-1".into(), offset: 0, delete: 5, insert: "Edited".into() });
    let edited = round_trip(&with_story, &edit);
    assert_eq!(edited.stories.iter().find(|story| story.id == "story-1").unwrap().content, "Edited");

    let delete = LayoutMutation::DeleteStory(semio_s_artifact_layout_layout_mutations_content::delete_story::DeleteStory { id: "story-2".into() });
    let deleted = round_trip(&edited, &delete);
    assert_eq!(deleted.stories.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn links_create_change_path_delete_round_trip() {
    let doc = sample_doc();
    let create = LayoutMutation::CreateLink(semio_s_artifact_layout_layout_mutations_content::create_link::CreateLink {
        link: semio_s_artifact_layout_layout_model::ImageLink { id: "link-2".into(), path: "b.png".into(), hash: "h2".into(), width: 5, height: 5, dpi: 72, color_profile: None, state: None, proxy_data_url: None, artifact_kind: String::new(), artifact_ref: String::new() },
        index: Some(1),
    });
    let with_link = round_trip(&doc, &create);
    assert_eq!(with_link.links.len(), 2);

    let relink = LayoutMutation::ChangeLinkPath(semio_s_artifact_layout_layout_mutations_content::change_link_path::ChangeLinkPath { id: "link-1".into(), new_path: "c.png".into() });
    let relinked = round_trip(&with_link, &relink);
    assert_eq!(relinked.links.iter().find(|link| link.id == "link-1").unwrap().path, "c.png");

    let delete = LayoutMutation::DeleteLink(semio_s_artifact_layout_layout_mutations_content::delete_link::DeleteLink { id: "link-2".into() });
    let deleted = round_trip(&relinked, &delete);
    assert_eq!(deleted.links.len(), 1);
}
//#endregion 📖stories / 🔗links

//#region ➕➖🕹️📏🎨🖊️🔤🔢frames
#[semio_framework_async_macros::async_test]
async fn frame_create_move_resize_style_delete_round_trip() {
    let doc = sample_doc();
    let create = LayoutMutation::CreateFrame(semio_s_artifact_layout_layout_mutations_frames::create_frame::CreateFrame { page_id: "page-1".into(), frame: new_rect("frame-2"), index: Some(1), layer_id: Some("layer-1".into()) });
    let with_frame = round_trip(&doc, &create);
    assert_eq!(with_frame.pages[0].frames.len(), 2);
    assert!(with_frame.pages[0].layers[0].object_ids.iter().any(|id| id == "frame-2"));

    let mv = LayoutMutation::MoveFrame(semio_s_artifact_layout_layout_mutations_frames::move_frame::MoveFrame { page_id: "page-1".into(), frame_id: "frame-1".into(), new_x: 99.0, new_y: 88.0 });
    let moved = round_trip(&with_frame, &mv);
    let bounds = moved.pages[0].frames.iter().find(|frame| frame.id() == "frame-1").unwrap().bounds();
    assert_eq!((bounds.x, bounds.y), (99.0, 88.0));

    let resize = LayoutMutation::ResizeFrame(semio_s_artifact_layout_layout_mutations_frames::resize_frame::ResizeFrame { page_id: "page-1".into(), frame_id: "frame-1".into(), new_width: 55.0, new_height: 66.0 });
    let resized = round_trip(&moved, &resize);
    let bounds = resized.pages[0].frames.iter().find(|frame| frame.id() == "frame-1").unwrap().bounds();
    assert_eq!((bounds.width, bounds.height), (55.0, 66.0));

    let fill = LayoutMutation::ChangeFrameFill(semio_s_artifact_layout_layout_mutations_frames::change_frame_fill::ChangeFrameFill { page_id: "page-1".into(), frame_id: "frame-1".into(), new_fill: Some([0.5, 0.5, 0.5, 1.0]) });
    let filled = round_trip(&resized, &fill);
    let Frame::Rect { fill, .. } = filled.pages[0].frames.iter().find(|frame| frame.id() == "frame-1").unwrap() else { panic!("expected rect") };
    assert_eq!(fill.unwrap(), [0.5, 0.5, 0.5, 1.0]);

    let stroke = LayoutMutation::ChangeFrameStroke(semio_s_artifact_layout_layout_mutations_frames::change_frame_stroke::ChangeFrameStroke { page_id: "page-1".into(), frame_id: "frame-1".into(), new_stroke: Some([0.1, 0.1, 0.1, 1.0]) });
    let stroked = round_trip(&filled, &stroke);
    let Frame::Rect { stroke, .. } = stroked.pages[0].frames.iter().find(|frame| frame.id() == "frame-1").unwrap() else { panic!("expected rect") };
    assert_eq!(stroke.unwrap(), [0.1, 0.1, 0.1, 1.0]);

    let delete = LayoutMutation::DeleteFrame(semio_s_artifact_layout_layout_mutations_frames::delete_frame::DeleteFrame { page_id: "page-1".into(), frame_id: "frame-2".into() });
    let deleted = round_trip(&stroked, &delete);
    assert_eq!(deleted.pages[0].frames.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn text_frame_wrap_mode_and_columns_round_trip_and_ignore_rect_fields() {
    let doc = sample_doc();
    let add = LayoutMutation::CreateFrame(semio_s_artifact_layout_layout_mutations_frames::create_frame::CreateFrame { page_id: "page-1".into(), frame: new_text("frame-text"), index: Some(0), layer_id: None });
    let with_text = protocol::apply_diff_cold(add.diff(&doc).diff(), &doc).expect("valid mutation diff");

    let wrap = LayoutMutation::ChangeFrameWrapMode(semio_s_artifact_layout_layout_mutations_frames::change_frame_wrap_mode::ChangeFrameWrapMode { page_id: "page-1".into(), frame_id: "frame-text".into(), new_wrap_mode: "column".into() });
    let wrapped = round_trip(&with_text, &wrap);
    let Frame::Text { wrap_mode, .. } = wrapped.pages[0].frames.iter().find(|frame| frame.id() == "frame-text").unwrap() else { panic!("expected text frame") };
    assert_eq!(wrap_mode, "column");

    let columns = LayoutMutation::ChangeFrameColumns(semio_s_artifact_layout_layout_mutations_frames::change_frame_columns::ChangeFrameColumns { page_id: "page-1".into(), frame_id: "frame-text".into(), new_columns: 3 });
    let columned = round_trip(&wrapped, &columns);
    let Frame::Text { columns, .. } = columned.pages[0].frames.iter().find(|frame| frame.id() == "frame-text").unwrap() else { panic!("expected text frame") };
    assert_eq!(*columns, 3);

    let fill_on_text = LayoutMutation::ChangeFrameFill(semio_s_artifact_layout_layout_mutations_frames::change_frame_fill::ChangeFrameFill { page_id: "page-1".into(), frame_id: "frame-text".into(), new_fill: Some([1.0, 0.0, 0.0, 1.0]) });
    let unchanged = protocol::apply_diff_cold(fill_on_text.diff(&columned).diff(), &columned).expect("valid mutation diff");
    assert_eq!(unchanged, columned, "fill patch on a text frame must be a no-op");
    assert!(fill_on_text.inverse(&columned).expect("valid retained mutation inverse fixture").is_empty());
}

#[semio_framework_async_macros::async_test]
async fn frame_mutations_are_no_ops_when_target_missing() {
    let doc = sample_doc();
    let apply = |operation: &LayoutMutation| protocol::apply_diff_cold(operation.diff(&doc).diff(), &doc).expect("valid mutation diff");

    let missing_page_create = LayoutMutation::CreateFrame(semio_s_artifact_layout_layout_mutations_frames::create_frame::CreateFrame { page_id: "no-page".into(), frame: new_rect("frame-x"), index: Some(0), layer_id: None });
    assert_eq!(apply(&missing_page_create), doc, "creating on a missing page must be a no-op");

    let unmatched_layer = LayoutMutation::CreateFrame(semio_s_artifact_layout_layout_mutations_frames::create_frame::CreateFrame { page_id: "page-1".into(), frame: new_rect("frame-y"), index: Some(0), layer_id: Some("no-layer".into()) });
    let result = apply(&unmatched_layer);
    assert_eq!(result, doc, "creating into a missing layer must be refused");
    assert!(unmatched_layer.inverse(&doc).expect("valid retained mutation inverse fixture").is_empty());

    let missing_page_delete = LayoutMutation::DeleteFrame(semio_s_artifact_layout_layout_mutations_frames::delete_frame::DeleteFrame { page_id: "no-page".into(), frame_id: "frame-1".into() });
    assert_eq!(apply(&missing_page_delete), doc);
    assert!(missing_page_delete.inverse(&doc).expect("valid retained mutation inverse fixture").is_empty());

    let missing_frame_delete = LayoutMutation::DeleteFrame(semio_s_artifact_layout_layout_mutations_frames::delete_frame::DeleteFrame { page_id: "page-1".into(), frame_id: "no-frame".into() });
    assert_eq!(apply(&missing_frame_delete), doc);
    assert!(missing_frame_delete.inverse(&doc).expect("valid retained mutation inverse fixture").is_empty());

    let missing_page_move = LayoutMutation::MoveFrame(semio_s_artifact_layout_layout_mutations_frames::move_frame::MoveFrame { page_id: "no-page".into(), frame_id: "frame-1".into(), new_x: 1.0, new_y: 1.0 });
    assert_eq!(apply(&missing_page_move), doc);
    assert!(missing_page_move.inverse(&doc).expect("valid retained mutation inverse fixture").is_empty());

    let missing_frame_resize = LayoutMutation::ResizeFrame(semio_s_artifact_layout_layout_mutations_frames::resize_frame::ResizeFrame { page_id: "page-1".into(), frame_id: "no-frame".into(), new_width: 1.0, new_height: 1.0 });
    assert_eq!(apply(&missing_frame_resize), doc);
    assert!(missing_frame_resize.inverse(&doc).expect("valid retained mutation inverse fixture").is_empty());
}
//#endregion ➕➖🕹️📏🎨🖊️🔤🔢frames

//#region ⚖️SemanticLaws
/// ⚖️ `assert_mutation_inverse_law`/`assert_mutation_diff_absorb_law` (`protocol::os_spr::protocol_laws`,
/// added by the Wave 0 mechanism pass) against every structurally distinct kind: an id-keyed
/// collection create/delete pair (with cascade capture), a nested-collection field patch, a
/// document-root scalar setter, index-addressed reorder, an atomic ≥2-field `update` facet, and
/// the remaining two id-keyed collections' representative verbs.
#[semio_framework_async_macros::async_test]
async fn create_page_obeys_the_inverse_and_absorb_laws() {
    let base = sample_doc();
    let mut page_2 = base.pages[0].clone();
    page_2.id = "page-9".into();
    page_2.frames.clear();
    for layer in &mut page_2.layers { layer.object_ids.clear(); }
    let create = LayoutMutation::CreatePage(semio_s_artifact_layout_layout_mutations_content::create_page::CreatePage { page: page_2, index: None });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &create).await;
    let d1 = create.diff(&base).diff().clone();
    let after = protocol::apply_diff_cold(&d1, &base).expect("valid mutation diff");
    let d2 = LayoutMutation::RenamePage(semio_s_artifact_layout_layout_mutations_content::rename_page::RenamePage { id: "page-9".into(), new_name: "Renamed".into() }).diff(&after).diff().clone();
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn move_frame_obeys_the_inverse_law() {
    let base = sample_doc();
    let mv = LayoutMutation::MoveFrame(semio_s_artifact_layout_layout_mutations_frames::move_frame::MoveFrame { page_id: "page-1".into(), frame_id: "frame-1".into(), new_x: 42.0, new_y: 43.0 });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mv).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_layout_obeys_the_inverse_law() {
    let base = sample_doc();
    let rename = LayoutMutation::RenameLayout(semio_s_artifact_layout_layout_mutations_content::rename_layout::RenameLayout { new_name: "Renamed".into() });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &rename).await;
}

/// ⚖️ `delete-page` — the cascade-capturing counterpart of `create-page`'s law test above; its
/// inverse must recreate the FULL removed `Page` (frames/layers/margins/columns included).
#[semio_framework_async_macros::async_test]
async fn delete_page_obeys_the_inverse_law() {
    let mut base = sample_doc();
    let mut page_2 = base.pages[0].clone();
    page_2.id = "page-2".into();
    page_2.frames.clear();
    for layer in &mut page_2.layers { layer.object_ids.clear(); }
    base.spreads[0].page_ids.push(page_2.id.clone());
    base.pages.push(page_2);
    let delete = LayoutMutation::DeletePage(semio_s_artifact_layout_layout_mutations_content::delete_page::DeletePage { id: "page-2".into() });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &delete).await;
}

/// ⚖️ `reorder-pages` — index-addressed-by-id law coverage (`reorder`'s inverse is
/// `reorder{from: min(to, len-1), to: from}` per `📓️taxonomy.md`'s addressing convention).
#[semio_framework_async_macros::async_test]
async fn reorder_pages_obeys_the_inverse_law() {
    let mut base = sample_doc();
    let mut page_2 = base.pages[0].clone();
    page_2.id = "page-2".into();
    page_2.frames.clear();
    for layer in &mut page_2.layers { layer.object_ids.clear(); }
    let mut page_3 = base.pages[0].clone();
    page_3.id = "page-3".into();
    page_3.frames.clear();
    for layer in &mut page_3.layers { layer.object_ids.clear(); }
    base.pages = vec![base.pages[0].clone(), page_2, page_3];
    let reorder = LayoutMutation::ReorderPages(semio_s_artifact_layout_layout_mutations_content::reorder_pages::ReorderPages { id: "page-1".into(), to_index: 2 });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &reorder).await;
}

/// ⚖️ `update-page-margins` — the atomic ≥2-field-facet `update` verb's law coverage.
#[semio_framework_async_macros::async_test]
async fn update_page_margins_obeys_the_inverse_law() {
    let base = sample_doc();
    let margins = LayoutMutation::UpdatePageMargins(semio_s_artifact_layout_layout_mutations_content::update_page_margins::UpdatePageMargins { id: "page-1".into(), top: 5.0, right: 6.0, bottom: 7.0, left: 8.0 });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &margins).await;
}

/// ⚖️ `change-frame-fill` — a nested-collection variant-specific field patch (Rect-only, no-op
/// on Text/Image frames).
#[semio_framework_async_macros::async_test]
async fn change_frame_fill_obeys_the_inverse_law() {
    let base = sample_doc();
    let fill = LayoutMutation::ChangeFrameFill(semio_s_artifact_layout_layout_mutations_frames::change_frame_fill::ChangeFrameFill { page_id: "page-1".into(), frame_id: "frame-1".into(), new_fill: Some([0.9, 0.1, 0.1, 1.0]) });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &fill).await;
}

/// ⚖️ `edit-story` / `create-link` — the remaining two id-keyed collections' representative
/// verbs (content-body replace, cross-collection create).
#[semio_framework_async_macros::async_test]
async fn edit_story_and_create_link_obey_the_inverse_law() {
    let base = sample_doc();
    let edit = LayoutMutation::EditStory(semio_s_artifact_layout_layout_mutations_content::edit_story::EditStory { id: "story-1".into(), offset: 0, delete: 5, insert: "Edited.".into() });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &edit).await;
    let link = LayoutMutation::CreateLink(semio_s_artifact_layout_layout_mutations_content::create_link::CreateLink {
        link: semio_s_artifact_layout_layout_model::ImageLink { id: "link-2".into(), path: "b.png".into(), hash: "h2".into(), width: 5, height: 5, dpi: 72, color_profile: None, state: None, proxy_data_url: None, artifact_kind: String::new(), artifact_ref: String::new() },
        index: None,
    });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &link).await;
}
//#endregion ⚖️SemanticLaws

#[semio_framework_async_macros::async_test]
async fn semantic_kinds_cover_every_variant() {
    assert_eq!(LayoutMutation::kinds().len(), KINDS.len(), "one semantic descriptor per declared kind");
    assert_eq!(KINDS.len(), 65, "the 65 leaves of the layout vocabulary");
    let mutation = LayoutMutation::RenameLayout(semio_s_artifact_layout_layout_mutations_content::rename_layout::RenameLayout { new_name: "x".into() });
    assert_eq!(mutation.semantics().kind, "rename-layout");
    assert_eq!(mutation.semantics().record, "RenamedLayout");
}

//#region 🔖️OutcomeLaws
/// ✅️ §C2/fan-out-recipe laws (`26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS`):
/// one `assert_missing_target_is_error` per verb family this facet implements
/// (create/delete/move-or-resize/reorder/rename/change/edit), plus one `assert_fatal_never_applies`
/// case. `reorder-pages`' payload is a single `{id, to_index}` move (no explicit order list), so
/// unlike `🕸️dag`'s `reorder_nodes` it can never produce a non-permutation — its Fatal-never-applies
/// coverage is carried by `create-page`'s duplicate-id case instead (see `🧪️w3-layout-log.txt`).
#[semio_framework_async_macros::async_test]
async fn create_frame_missing_target_is_error() {
    let base = sample_doc();
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &LayoutMutation::CreateFrame(semio_s_artifact_layout_layout_mutations_frames::create_frame::CreateFrame { page_id: "no-page".into(), frame: new_rect("frame-x"), index: None, layer_id: None })).await;
}

#[semio_framework_async_macros::async_test]
async fn delete_frame_missing_target_is_error() {
    let base = sample_doc();
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &LayoutMutation::DeleteFrame(semio_s_artifact_layout_layout_mutations_frames::delete_frame::DeleteFrame { page_id: "page-1".into(), frame_id: "ghost".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn move_frame_missing_target_is_error() {
    let base = sample_doc();
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &LayoutMutation::MoveFrame(semio_s_artifact_layout_layout_mutations_frames::move_frame::MoveFrame { page_id: "page-1".into(), frame_id: "ghost".into(), new_x: 1.0, new_y: 1.0 })).await;
}

#[semio_framework_async_macros::async_test]
async fn reorder_pages_missing_target_is_error() {
    let base = sample_doc();
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &LayoutMutation::ReorderPages(semio_s_artifact_layout_layout_mutations_content::reorder_pages::ReorderPages { id: "ghost".into(), to_index: 0 })).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_page_missing_target_is_error() {
    let base = sample_doc();
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &LayoutMutation::RenamePage(semio_s_artifact_layout_layout_mutations_content::rename_page::RenamePage { id: "ghost".into(), new_name: "x".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn change_page_height_missing_target_is_error() {
    let base = sample_doc();
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &LayoutMutation::ChangePageHeight(semio_s_artifact_layout_layout_mutations_content::change_page_height::ChangePageHeight { id: "ghost".into(), new_height: 1.0 })).await;
}

#[semio_framework_async_macros::async_test]
async fn edit_story_missing_target_is_error() {
    let base = sample_doc();
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &LayoutMutation::EditStory(semio_s_artifact_layout_layout_mutations_content::edit_story::EditStory { id: "ghost".into(), offset: 0, delete: 0, insert: "x".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn create_page_duplicate_id_is_fatal() {
    let base = sample_doc();
    let duplicate = base.pages[0].clone();
    let outcome = LayoutMutation::CreatePage(semio_s_artifact_layout_layout_mutations_content::create_page::CreatePage { page: duplicate, index: None }).diff(&base);
    protocol::os_spr::protocol_laws::assert_fatal_never_applies(&outcome).await;
    assert_eq!(outcome.worst_level(), Some(semio_framework_diagnostic::Severity::Fatal));
}
//#endregion 🔖️OutcomeLaws

//#region 🧾️WireWitnesses
/// 🧾️ Every committed payload-only wire witness decodes through `LayoutMutation`'s `FromValue` and re-encodes to exactly the
/// committed JSON — the leaves no before/after quintet covers.
#[test]
fn committed_wire_witnesses_are_the_canonical_wire() {
    for witness in [
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖋️create-character-style/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-character-style/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎨️update-character-style/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📖️update-parent-page/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📓️update-spread/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🗄️set-page-parent/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📐️set-page-guides/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/✒️set-story-runs/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎚️update-link/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📎set-page-overrides/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📑create-layer/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧲set-frame-layer/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🪜reorder-frame/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📑️update-text-frame/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🃏️update-card-frame/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🗂️update-layer/🧾️wire-witness/🦠️mutation/🔣️.json"),
        &crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📝️update-paragraph-style/🧾️wire-witness/🦠️mutation/🔣️.json"),
    ] {
        semio_os_store_test_support::assert_wire_witness::<LayoutMutation>(witness);
    }
}
//#endregion 🧾️WireWitnesses

//#region 🖼️FrameSelectionLaws
fn drag_frames(targets: &[&str], dx: f64, dy: f64) -> LayoutMutation {
    LayoutMutation::DragFrames(drag_frames::DragFrames { page_id: "page-1".into(), targets: targets.iter().map(|id| id.to_string()).collect(), dx, dy })
}

fn rotate_frames(targets: &[&str], pivot: (f64, f64), angle: f64) -> LayoutMutation {
    LayoutMutation::RotateFrames(rotate_frames::RotateFrames { page_id: "page-1".into(), targets: targets.iter().map(|id| id.to_string()).collect(), pivot_x: pivot.0, pivot_y: pivot.1, angle })
}

fn scale_frames(targets: &[&str], pivot: (f64, f64), sx: f64, sy: f64) -> LayoutMutation {
    LayoutMutation::ScaleFrames(scale_frames::ScaleFrames { page_id: "page-1".into(), targets: targets.iter().map(|id| id.to_string()).collect(), pivot_x: pivot.0, pivot_y: pivot.1, sx, sy })
}

fn applied(document: &LayoutSnapshot, mutation: &LayoutMutation) -> LayoutSnapshot {
    protocol::apply_diff_cold(mutation.diff(document).diff(), document).expect("the frame-selection leaf applies")
}

fn bounds_of(document: &LayoutSnapshot, id: &str) -> LayoutBounds {
    document.pages[0].frames.iter().find(|frame| frame.id() == id).expect("frame").bounds().clone()
}

/// 🔁️ A frame-selection leaf states intent, not a final state: the same drag replayed on a base where the frame already
/// moved lands exactly offset-away from THAT base, two turns about one pivot compose, and a scaling multiplies the extent
/// the base carries — and every inverse restores its base exactly.
#[semio_framework_async_macros::async_test]
async fn frame_selection_leaves_replay_on_a_moved_base() {
    for start in [10.0, -35.5] {
        let mut document = sample_doc();
        document = applied(&document, &LayoutMutation::MoveFrame(semio_s_artifact_layout_layout_mutations_frames::move_frame::MoveFrame { page_id: "page-1".into(), frame_id: "frame-1".into(), new_x: start, new_y: start }));
        let dragged = round_trip(&document, &drag_frames(&["frame-1"], 4.0, -2.0));
        assert_eq!((bounds_of(&dragged, "frame-1").x, bounds_of(&dragged, "frame-1").y), (start + 4.0, start - 2.0));
    }
    let base = sample_doc();
    let turned = round_trip(&round_trip(&base, &rotate_frames(&["frame-1"], (30.0, 30.0), 0.25)), &rotate_frames(&["frame-1"], (30.0, 30.0), 0.5));
    assert_eq!(bounds_of(&turned, "frame-1").rotation, 0.75, "two turns about one pivot compose");
    let scaled = round_trip(&round_trip(&base, &scale_frames(&["frame-1"], (30.0, 30.0), 2.0, 1.0)), &scale_frames(&["frame-1"], (30.0, 30.0), 1.5, 0.5));
    assert_eq!((bounds_of(&scaled, "frame-1").width, bounds_of(&scaled, "frame-1").height), (120.0, 20.0), "factors multiply the base extent");
}

/// 🗣️ Every frame-selection leaf's history label is a real sentence in both locales.
#[semio_framework_async_macros::async_test]
async fn frame_selection_labels_are_localized() {
    let label = |mutation: LayoutMutation| serde_json::to_string(&<LayoutMutation as SemanticMutation<LayoutSnapshot>>::label(&mutation)).expect("label serializes");
    let drag = label(drag_frames(&["frame-1", "frame-2"], 1.5, -2.0));
    assert!(drag.contains("Drag 2 frames by (1.5, -2)") && drag.contains("2 Rahmen um (1,5; -2) ziehen"), "{drag}");
    let turn = label(rotate_frames(&["frame-1"], (0.0, 0.0), std::f64::consts::FRAC_PI_2));
    assert!(turn.contains("Rotate 1 frame by 90°") && turn.contains("1 Rahmen um 90° drehen"), "{turn}");
    let scaling = label(scale_frames(&["frame-1"], (0.0, 0.0), 2.0, 0.25));
    assert!(scaling.contains("Scale 1 frame by (2, 0.25)") && scaling.contains("1 Rahmen um (2; 0,25) skalieren"), "{scaling}");
}

/// ✏️ Each frame-selection leaf is editable through its payload value: the input schema is declared, and the payload
/// round-trips through `payload_value`/`with_payload_value` with an edited offset.
#[semio_framework_async_macros::async_test]
async fn frame_selection_leaves_are_editable_through_their_payload_value() {
    let drag = drag_frames(&["frame-1"], 1.0, 0.0);
    assert!(Mutation::<LayoutSnapshot>::input_schema(&drag).is_some_and(|schema| schema.contains("\"targets\"") && schema.contains("x-semio-ui")));
    let edited = Mutation::<LayoutSnapshot>::with_payload_value(&drag, semio_framework_value::DslValue::from(&serde_json::json!({ "pageId": "page-1", "targets": ["frame-1"], "dx": 6.0, "dy": -1.0 }))).expect("an edited payload value decodes");
    assert_eq!(edited, drag_frames(&["frame-1"], 6.0, -1.0));
}

/// ⏪️ Time travel edits a frame-selection leaf's inputs, never the gesture: a drag superseded with a new offset previews
/// as the state before it plus the draft, and its Report replay re-applies every downstream turn and scaling onto the
/// edited frame — exactly the fresh fold of the edited log, deterministically; overwrite commits that fold.
#[semio_framework_async_macros::async_test]
async fn a_drag_edited_in_history_replays_its_downstream() {
    use protocol::OpBinary;
    let mut store = semio_s_artifact_layout_layout_host::new_layout_store(store::os_store::document_materialize::create_document_envelope::<LayoutSnapshot, LayoutMutation>(semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA, "frame-selection-time-travel", sample_doc(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("the store opens");
    let log = [drag_frames(&["frame-1"], 10.0, 0.0), rotate_frames(&["frame-1"], (40.0, 30.0), std::f64::consts::FRAC_PI_2), scale_frames(&["frame-1"], (40.0, 30.0), 2.0, 2.0)];
    for mutation in &log {
        store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![mutation.clone()], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("a frame transform applies");
    }
    let ids: Vec<protocol::MutationId> = store.mutation_ops().expect("applied operations").into_iter().map(|operation| operation.mutation_id).collect();
    assert_eq!(ids.len(), 3, "one applied op per gesture");
    let edited = drag_frames(&["frame-1"], -5.0, 20.0);
    let drafts: protocol::HistoryInputDrafts = [(ids[0].clone(), protocol::InputReplacement::Input { schema: semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA.into(), payload: edited.encode_op().expect("the edited leaf encodes") })].into_iter().collect();
    let preview_base = store.state_before(&ids[0], &drafts).expect("the preview base folds").as_ref().clone();
    assert_eq!(preview_base, sample_doc(), "the preview base is the state right before the edited drag");
    let preview = applied(&preview_base, &edited);
    assert_eq!((bounds_of(&preview, "frame-1").x, bounds_of(&preview, "frame-1").y, bounds_of(&preview, "frame-1").rotation), (5.0, 30.0, 0.0), "the preview shows the draft and nothing downstream");
    let mut fresh = sample_doc();
    for mutation in [edited, log[1].clone(), log[2].clone()] {
        fresh = applied(&fresh, &mutation);
    }
    for attempt in 0..2 {
        let mut replay = store.begin_report_replay(&drafts, Some(&ids[0])).expect("the replay begins at the edited drag");
        assert!(matches!(replay.step(store.replay_edits(), &mut || false).expect("the replay steps"), store::os_store::replay::ReplayStep::Finished(_)));
        let result = replay.finish().expect("a finished replay yields its result");
        assert!(!store.replay_report(&result).expect("report").blocks_finalize(), "a clean edit never blocks finalizing");
        assert_eq!(result.state().expect("the replay reached a state").as_ref(), &fresh, "replay {attempt} equals the fresh fold of the edited log");
        if attempt == 1 {
            store.commit_finished_replay(result, store::HistoryFinalization::Overwrite, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("overwrite commits");
        } else {
            store.retire_replay_result(result).expect("an uncommitted replay result retires");
        }
    }
    assert_eq!(store.snapshot_ref(), &fresh, "the overwritten history folds to the edited state");
    let rotated = bounds_of(&fresh, "frame-1");
    assert_eq!(rotated.rotation, std::f64::consts::FRAC_PI_2, "the downstream turn lands on the edited frame");
    assert_eq!((rotated.width, rotated.height), (80.0, 80.0), "the downstream scaling lands on the edited frame");
}

/// 🧺️ Every committed quintet's inverse fits the fold footprint its leaf schema declares (`x-semio-inverse-rows`) — the
/// Artifact lane admits the forward row plus exactly that many inverse rows, so an under-declared leaf fail-closes its
/// gesture — and a multi-frame drag, turn and scaling declare exactly the rows they restore.
#[test]
fn every_committed_inverse_fits_its_declared_fold_footprint() {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../🧪️tests/🧫️fixtures/🧬️mutations"));
    let mut checked = 0;
    for leaf in std::fs::read_dir(root).expect("the committed fixture tree").flatten() {
        for case in std::fs::read_dir(leaf.path()).expect("the leaf's cases").flatten() {
            let (Ok(before), Ok(payload)) = (std::fs::read_to_string(case.path().join("📸️snapshot/⬅️before/🔣️.json")), std::fs::read_to_string(case.path().join("🦠️mutation/🔣️.json"))) else { continue };
            let (base, mutation) = bridge_decode_pair(&before, &payload).expect("the committed quintet decodes");
            let (rows, declared) = (mutation.inverse(&base).expect("valid retained mutation inverse fixture").len(), mutation.inverse_rows());
            assert!(rows <= declared, "{}: inverts to {rows} rows but declares {declared}", case.path().display());
            checked += 1;
        }
    }
    assert!(checked >= 45, "every committed before/after quintet is checked, saw {checked}");
    let mut document = sample_doc();
    document.pages[0].frames.push(new_rect("frame-2"));
    for mutation in [drag_frames(&["frame-1", "frame-2"], 3.0, 4.0), rotate_frames(&["frame-1", "frame-2"], (5.0, 5.0), 0.5), scale_frames(&["frame-1", "frame-2"], (5.0, 5.0), 2.0, 3.0)] {
        assert_eq!(mutation.inverse(&document).expect("valid retained mutation inverse fixture").len(), mutation.inverse_rows(), "{mutation:?} declares exactly the rows it restores");
    }
}
//#endregion 🖼️FrameSelectionLaws

#[test]
fn replacing_content_of_a_shared_parent_page_declares_every_restored_page() {
    let mut document = sample_doc();
    let parent: semio_s_artifact_layout_layout_model::ParentPage = semio_framework_pack_json::from_json_str(r#"{"id":"parent-shared","name":"Template","width":200,"height":300,"layerIds":[],"layers":[],"frames":[]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    document.parent_pages.push(parent);
    let mut second = document.pages[0].clone();
    second.id = "page-shared".into();
    second.frames.clear();
    second.layers.iter_mut().for_each(|layer| layer.object_ids.clear());
    document.pages.push(second);
    document.spreads[0].page_ids.push("page-shared".into());
    document.pages.iter_mut().for_each(|page| page.parent_page_id = Some("parent-shared".into()));
    let layer: semio_s_artifact_layout_layout_model::Layer = semio_framework_pack_json::from_json_str(r#"{"id":"parent-layer","name":"Parent","visible":true,"locked":false,"objectIds":[]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mutation = LayoutMutation::SetParentPageContent(set_parent_page_content::SetParentPageContent { id: "parent-shared".into(), layers: vec![layer], frames: Vec::new() });
    let rows = mutation.inverse(&document).expect("valid parent content inverse").len();
    assert_eq!(rows, document.pages.len() + 1);
    assert!(rows <= mutation.inverse_rows(), "inverts to {rows} rows but declares {}", mutation.inverse_rows());
}

/// 🗄️ Replacing shared parent content commits through the real store and one undo restores the document, for one inheriting page and for several.
#[semio_framework_async_macros::async_test]
async fn parent_content_replacement_commits_and_undoes_through_the_store() {
    for inheriting in [1usize, 3] {
        let mut document = sample_doc();
        let parent: semio_s_artifact_layout_layout_model::ParentPage = semio_framework_pack_json::from_json_str(r#"{"id":"parent-shared","name":"Template","width":200,"height":300,"layerIds":[],"layers":[],"frames":[]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        document.parent_pages.push(parent);
        for index in 1..inheriting {
            let mut page = document.pages[0].clone();
            page.id = format!("page-shared-{index}");
            page.frames.clear();
            page.layers.iter_mut().for_each(|layer| layer.object_ids.clear());
            document.spreads[0].page_ids.push(page.id.clone());
            document.pages.push(page);
        }
        document.pages.iter_mut().for_each(|page| page.parent_page_id = Some("parent-shared".into()));
        let layer: semio_s_artifact_layout_layout_model::Layer = semio_framework_pack_json::from_json_str(r#"{"id":"parent-layer","name":"Parent","visible":true,"locked":false,"objectIds":[]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mutation = LayoutMutation::SetParentPageContent(set_parent_page_content::SetParentPageContent { id: "parent-shared".into(), layers: vec![layer], frames: Vec::new() });
        let replaced = applied(&document, &mutation);
        assert_ne!(replaced, document);
        let mut store = semio_s_artifact_layout_layout_host::new_layout_store(store::os_store::document_materialize::create_document_envelope::<LayoutSnapshot, LayoutMutation>(semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA, "shared-parent-content", document.clone(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("the store opens");
        publish_in_batch(&mut store, mutation).unwrap_or_else(|error| panic!("{inheriting} inheriting pages: the edit is refused: {error}"));
        assert_eq!(store.snapshot_ref(), &replaced, "{inheriting} inheriting pages: the edit commits");
        store.dispatch(store::os_store::store_schema::ArtifactCommand::Undo, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.unwrap_or_else(|error| panic!("{inheriting} inheriting pages: undo is refused: {error}"));
        assert_eq!(store.snapshot_ref(), &document, "{inheriting} inheriting pages: undo restores the document");
    }
}

/// 🧺️ Publishes one mutation as the editor's document lane does, in a batched publication that admits its declared inverse rows, and closes the publication whether it published or was refused.
fn publish_in_batch(store: &mut semio_s_artifact_layout_layout_host::OwnedLayoutStore, mutation: LayoutMutation) -> Result<(), semio_os_kernel::os_vcs::VcsError> {
    use store::os_store::one_item_publication::{ArtifactStoreOneItemAdvance, ArtifactStoreOneItemPreparationFactory};
    let close = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 262144, maximum_depth: 4096 };
    let mut receiving = semio_os_store_testing_prelude::FixtureStoreReceiving::new(close);
    let factory: std::sync::Arc<dyn ArtifactStoreOneItemPreparationFactory<LayoutSnapshot, LayoutMutation>> = store::os_store::cold_mutation_apply_preparation_factory::<LayoutSnapshot, LayoutMutation>();
    let (generation, revision, actor) = (store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone());
    let mut publication = store
        .begin_apply_batch(semio_framework_job_context::OperationId(1), generation, revision, actor, vec![mutation], store::os_store::store_schema::HistoryLane::Document, Some(&factory), None)
        .unwrap_or_else(|rejected| panic!("batch admission: {}", rejected.reason));
    let mut outcome = None;
    for _ in 0..4_194_304 {
        match receiving.receive_with_work(|control| store.advance_apply_batch(&mut publication, close.maximum_copy_bytes, grant, control)) {
            Ok(ArtifactStoreOneItemAdvance::Published(_, _)) => {
                assert!(publication.acknowledge(), "a published batch acknowledges");
                outcome = Some(Ok(()));
                break;
            }
            Ok(ArtifactStoreOneItemAdvance::PreparationRefused) => panic!("batch preparation refused: {:?}", publication.fault().map(ToString::to_string)),
            Ok(_) => {}
            Err(error) => {
                outcome = Some(Err(error));
                break;
            }
        }
    }
    let outcome = outcome.expect("the batch neither published nor was refused");
    publication.begin_close();
    let stock = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1 << 22, maximum_copy_bytes: 1 << 29, maximum_capacity_bytes: 1 << 29, maximum_release_bytes: 1 << 29, maximum_depth: 256 };
    let mut closer = semio_framework_job_testing_caller::OriginalJobFixtureCaller::admit(semio_framework_job_context::OperationId(2), semio_framework_job_context::Generation(1), stock, || Some(0), u64::MAX, 1 << 30);
    for _ in 0..4_194_304 {
        let step = closer.with_effect(close, |effect| publication.close_step(effect)).ok().and_then(Result::ok).expect("the batch publication closes");
        if matches!(step, semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) {
            assert!(publication.terminal_is_empty(), "a closed publication keeps nothing");
            let stock = closer.stock();
            closer.retire(stock);
            return outcome;
        }
    }
    panic!("the batch publication never closes");
}

/// 🧺️ Every accepted case of the shared group corpus commits through the editor's retained lane to the expected groups, and one undo restores the document.
#[semio_framework_async_macros::async_test]
async fn group_changes_commit_and_undo_through_the_store() {
    let corpus: serde_json::Value = serde_json::from_str(&crate::test_fixture_text("../../../../🧪️tests/🧫️fixtures/🧺️groups/🔣️.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (document, mutation) = bridge_decode_pair(&case["before"].to_string(), &case["mutation"].to_string()).unwrap();
        let expected: Vec<semio_s_artifact_layout_layout_model::FrameGroup> = semio_framework_pack_json::from_json_str(&case["groups"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let next = applied(&document, &mutation);
        assert_eq!(next.pages[0].groups, expected, "{name}: cold groups");
        if !case["accepted"].as_bool().unwrap() {
            assert_eq!(next, document, "{name}: a refused change leaves the document");
            continue;
        }
        let mut store = semio_s_artifact_layout_layout_host::new_layout_store(store::os_store::document_materialize::create_document_envelope::<LayoutSnapshot, LayoutMutation>(semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA, "groups", document.clone(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
        publish_in_batch(&mut store, mutation).unwrap_or_else(|error| panic!("{name}: the edit is refused: {error}"));
        assert_eq!(store.snapshot_ref(), &next, "{name}: the retained edit matches the cold one");
        store.dispatch(store::os_store::store_schema::ArtifactCommand::Undo, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.unwrap_or_else(|error| panic!("{name}: undo is refused: {error}"));
        assert_eq!(store.snapshot_ref(), &document, "{name}: undo restores the document");
    }
}
