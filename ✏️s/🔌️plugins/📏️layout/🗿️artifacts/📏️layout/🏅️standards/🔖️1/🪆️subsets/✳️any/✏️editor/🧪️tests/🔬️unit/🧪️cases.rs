#![cfg(test)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_layout_layout_editor::unit_tests::context;
use semio_s_artifact_layout_layout_editor_panels::document::LAYOUT_PLAY_BODY_ARTIFACT;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::{LAYOUT_PLAY_BODY_BLUEPRINT, LAYOUT_PLAY_SURFACE_BLUEPRINT, LAYOUT_PLAY_WINDOW_BLUEPRINT};
use semio_s_artifact_layout_layout_editor_panels::catalogue::LAYOUT_PLAY_BODY_CATALOGUE;
use semio_s_artifact_layout_layout_editor_panels::inspection::LAYOUT_PLAY_BODY_INSPECTION;
use semio_s_artifact_layout_layout_editor_panels::preflight::{LAYOUT_PLAY_BODY_PREFLIGHT, run_layout_preflight};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::{LAYOUT_PLAY_BODY_PREVIEW, LAYOUT_PLAY_WINDOW_PREVIEW};
use semio_s_artifact_layout_layout_editor::{LayoutCommand, LayoutPlayApp, create_layout_app};
use semio_s_artifact_layout_layout_editor_panels::terminology::layout_labels;
use semio_s_artifact_layout_layout_editor::unit_tests::context::{dispatch, layout_app, layout_app_with_registry, render, test_screen_point};
use semio_plugin::artifact_app_laws;
use semio_plugin::PluginApp;
use semio_plugin::{ArtifactEditor, ArtifactView, DslValue, Media, MediaClass, MediaError, MediaForm, MediaPayload, MediaType};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

#[path = "../../📋️clipboard/🧪️tests/window.rs"]
mod clipboard_window;

fn layout_history_manifest() -> semio_plugin::App {
    semio_plugin::App { definition: create_layout_app(), examples: Vec::new() }
}
semio_plugin::history_edit_acceptance_law!("layout", LayoutPlayApp, layout_history_manifest, "../../../../..");

#[path = "📶️activity.rs"]
mod activity;

#[path = "📦️archive.rs"]
mod archive;

#[path = "🖱️canvas-gestures.rs"]
mod canvas_gestures;

#[path = "🤝️two-client/🦀️.rs"]
mod two_client;

#[path = "🖼️card-original.rs"]
mod card_original;

#[path = "🖍️drawing-render.rs"]
mod drawing_render;

#[path = "🧺️arrangements.rs"]
mod arrangements;
#[path = "🌱️page-drawing-creation.rs"]
mod page_drawing_creation;

//#region 🔖️CommandSurface
/// 🏷️ Every declared manifest action id must be reachable as exactly one command row, and every row's
/// wire keyword must be distinct — the cross-cutting invariant `app_commands!` is there to hold.
#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_and_match_the_declared_manifest_actions() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(|command| command.command_id()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    let mut declared: Vec<&str> = LayoutCommand::TOOL_JOB_IDS.to_vec();
    declared.sort_unstable();
    assert_eq!(sorted, declared, "every LayoutCommand row declared by `app_commands!` must be covered by every_command()");
}

/// ⚖️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// ⚖️ LAW: the leading token of every printed op line is the row's `dsl` wire keyword — the exact
/// `as` literal declared in the `app_commands!` invocation above. Unlike flow (where the wire
/// pre-existing `📡️protocol` crate deliberately shortened every `set*` view command's wire keyword
/// forward verbatim, not a drift.
#[semio_framework_async_macros::async_test]
async fn every_printed_op_line_starts_with_the_rows_wire_keyword() {
    let expected_keyword = |id: &str| -> &'static str {
        match id {
            "setActivePage" => "active-page",
            "setCamera" => "camera",
            "focusPreflightIssue" => "focus-preflight-issue",
            "canvasPointerDown" => "canvas-pointer-down",
            "canvasPointerMove" => "canvas-pointer-move",
            "canvasPointerUp" => "canvas-pointer-up",
            "canvasDragOver" => "canvas-drag-over",
            "canvasDragLeave" => "canvas-drag-leave",
            "addFrame" => "add-frame",
            "addPage" => "add-page",
            "patchPage" => "patch-page",
            "patchFrame" => "patch-frame",
            "canvasDrop" => "canvas-drop",
            "importFile" => "import-file",
            "exportPng" => "export-png",
            "exportSvg" => "export-svg",
            "exportPdf" => "export-pdf",
            "exportStep" => "export-step",
            "exportIdml" => "export-idml",
            "exportDxf" => "export-dxf",
            "exportDwg" => "export-dwg",
            "exportPackage" => "export-package",
            "deleteSelection" => "delete-selection",
            "translateSelection" => "translate-selection",
            "rotateSelection" => "rotate-selection",
            "scaleSelection" => "scale-selection",
            "patchDocument" => "patch-document",
            "clearPageDrawing" => "clear-page-drawing",
            "createPageDrawing" => "create-page-drawing",
            "streamTranslateSelection" => "stream-translate-selection",
            "streamRotateSelection" => "stream-rotate-selection",
            "streamScaleSelection" => "stream-scale-selection",
            "abortTransform" => "abort-transform",
            "zoomToPage" => "zoom-to-page",
            "zoomToSelection" => "zoom-to-selection",
            "setWindowOption" => "set-window-option",
            "setTransformHandle" => "set-transform-handle",
            "pickImage" => "pick-image",
            "selectNextFrame" => "select-next-frame",
            "selectPreviousFrame" => "select-previous-frame",
            "nudgeSelection" => "nudge-selection",
            "duplicateSelection" => "duplicate-selection",
            "alignSelection" => "align-selection",
            "distributeSelection" => "distribute-selection",
            "orderSelection" => "order-selection",
            "flagSelection" => "flag-selection",
            "arrangePage" => "arrange-page",
            "zoomIn" => "zoom-in",
            "zoomOut" => "zoom-out",
            "zoomActual" => "zoom-actual",
            "pickImportFile" => "pick-import-file",
            "canvasDoubleClick" => "canvas-double-click",
            "editText" => "edit-text",
            "textEditInput" => "text-edit-input",
            "textEditCommit" => "text-edit-commit",
            "textEditCancel" => "text-edit-cancel",
            "styleTextSelection" => "style-text-selection",
            "toggleBold" => "toggle-bold",
            "toggleItalic" => "toggle-italic",
            "importDocument" => "import-document",
            "importDocumentRequest" => "import-document-request",
            "exportJson" => "export-json",
            "setPageFormat" => "set-page-format",
            "setPageOrientation" => "set-page-orientation",
            "findNext" => "find-next",
            "findPrevious" => "find-previous",
            "replaceText" => "replace-text",
            "replaceAllText" => "replace-all-text",
            "setFind" => "set-find",
            "groupSelection" => "group-selection",
            "ungroupSelection" => "ungroup-selection",
            "leaveGroup" => "leave-group",
            "renamePageGroup" => "rename-page-group",
            "insertPageNumber" => "insert-page-number",
            "insertPageCount" => "insert-page-count",
            other => panic!("every_command() row {other} missing from this test's expected-keyword table"),
        }
    };
    for command in every_command() {
        let id = command.command_id();
        let expected = expected_keyword(id);
        let printed = protocol::OpText::print_op(&command);
        assert_eq!(printed.split(' ').next().unwrap_or_default(), expected, "wire keyword drifted for command {id}: {printed:?}");
    }
}

/// ⚖️ Rows whose `Option` fields make `None`/`Some` distinct wire cases round-trip text/binary
/// identically either way — the enum's binary ordinal shifted when `setSelection`/`setHover`
/// were deleted (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM), so this no longer
/// pins exact historical bytes (greenfield: no back-compat), only text/binary equivalence.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_round_trip_text_and_binary_either_way() {
    use semio_s_artifact_layout_layout_model::LayoutCamera;
    let cases: [(LayoutCommand, &str); 3] = [
        (LayoutCommand::CanvasPointerMove(semio_s_artifact_layout_layout_editor_commands::canvas_pointer_move::CanvasPointerMove { surface_id: None, x: 1.0, y: 2.0, width: 800.0, height: 600.0, samples: Vec::new(), ..Default::default() }), "canvas-pointer-move x=1 y=2 width=800 height=600 shift=false alt=false ctrl=false meta=false samples=[ ]"),
        (LayoutCommand::AddFrame(semio_s_artifact_layout_layout_editor_commands::add_frame::AddFrame { kind: "rect".into(), x: Some(1.0), y: None, page_id: None }), "add-frame kind=rect x=1"),
        (LayoutCommand::SetCamera(semio_s_artifact_layout_layout_editor_commands::set_camera::SetCamera { surface_id: None, camera: LayoutCamera { x: 1.0, y: 2.0, zoom: 1.5 } }), "camera camera { x=1 y=2 zoom=1.5 }"),
    ];
    for (command, text) in cases {
        assert_eq!(protocol::OpText::print_op(&command), text);
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// 🧾️ One representative value per row, in declaration (= binary ordinal) order.
pub fn every_command() -> Vec<LayoutCommand> {
    use semio_s_artifact_layout_layout_model::LayoutCamera;
    vec![
        LayoutCommand::SetActivePage(semio_s_artifact_layout_layout_editor_commands::set_active_page::SetActivePage { page_id: "page-2".into() }),
        LayoutCommand::FocusPreflightIssue(semio_s_artifact_layout_layout_editor_panels::focus_preflight_issue::FocusPreflightIssue { object_id: Some("frame-1".into()), page_id: Some("page-1".into()) }),
        LayoutCommand::CanvasPointerDown(semio_s_artifact_layout_layout_editor_commands::canvas_pointer_down::CanvasPointerDown { surface_id: Some("layout.play.blueprint".into()), button: 0, extend: false, x: 1.0, y: 2.0, width: 800.0, height: 600.0, ..Default::default() }),
        LayoutCommand::CanvasPointerMove(semio_s_artifact_layout_layout_editor_commands::canvas_pointer_move::CanvasPointerMove { surface_id: None, x: 1.0, y: 2.0, width: 800.0, height: 600.0, samples: vec![[0.5, 1.5], [1.0, 2.0]], ..Default::default() }),
        LayoutCommand::CanvasPointerUp(semio_s_artifact_layout_layout_editor_commands::canvas_pointer_up::CanvasPointerUp { cancelled: false, ..Default::default() }),
        LayoutCommand::CanvasDragOver(semio_s_artifact_layout_layout_editor_commands::canvas_drag_over::CanvasDragOver { surface_id: Some("layout.play.blueprint".into()), kind: "rect".into(), x: 1.0, y: 2.0, width: 800.0, height: 600.0 }),
        LayoutCommand::CanvasDragLeave(semio_s_artifact_layout_layout_editor_commands::canvas_drag_leave::CanvasDragLeave {}),
        LayoutCommand::SetCamera(semio_s_artifact_layout_layout_editor_commands::set_camera::SetCamera { surface_id: None, camera: LayoutCamera { x: 1.0, y: 2.0, zoom: 1.5 } }),
        LayoutCommand::AddFrame(semio_s_artifact_layout_layout_editor_commands::add_frame::AddFrame { kind: "rect".into(), x: Some(1.0), y: None, page_id: None }),
        LayoutCommand::AddPage(semio_s_artifact_layout_layout_editor_commands::add_page::AddPage { after_page_id: None }),
        LayoutCommand::PatchPage(semio_s_artifact_layout_layout_editor_commands::patch_page::PatchPage { page_id: Some("page-1".into()), field: "width".into(), value: "300".into() }),
        LayoutCommand::PatchFrame(semio_s_artifact_layout_layout_editor_commands::patch_frame::PatchFrame { frame_id: "frame-1".into(), page_id: Some("page-1".into()), field: "fill".into(), value: "0.5, 0.4, 0.3, 1".into() }),
        LayoutCommand::CanvasDrop(semio_s_artifact_layout_layout_editor_commands::canvas_drop::CanvasDrop { surface_id: Some("layout.play.blueprint".into()), kind: "rect".into(), x: 1.0, y: 2.0, width: 800.0, height: 600.0, artifact_ref: String::new(), proxy_data_url: String::new(), source_document_id: None, source_link_id: None }),
        LayoutCommand::ExportPng(semio_s_artifact_layout_layout_editor_commands::export_png::ExportPng { page_id: Some("page-1".into()), pages: None, scale: None, dpi: None }),
        LayoutCommand::ExportSvg(semio_s_artifact_layout_layout_editor_commands::export_svg::ExportSvg { page_id: None, pages: None }),
        LayoutCommand::ExportPdf(semio_s_artifact_layout_layout_editor_commands::export_pdf::ExportPdf { page_id: None, pages: None }),
        LayoutCommand::ExportStep(semio_s_artifact_layout_layout_editor_commands::export_step::ExportStep { page_id: None }),
        LayoutCommand::ExportIdml(semio_s_artifact_layout_layout_editor_commands::export_idml::ExportIdml {}),
        LayoutCommand::ExportDxf(semio_s_artifact_layout_layout_editor_commands::export_dxf::ExportDxf {}),
        LayoutCommand::ExportDwg(semio_s_artifact_layout_layout_editor_commands::export_dwg::ExportDwg {}),
        LayoutCommand::ExportPackage(semio_s_artifact_layout_layout_editor_commands::export_package::ExportPackage {}),
        LayoutCommand::DeleteSelection(semio_s_artifact_layout_layout_editor_commands::delete_selection::DeleteSelection {}),
        LayoutCommand::TranslateSelection(semio_s_artifact_layout_layout_editor_commands::gumball::TranslateSelection { ids: vec!["frame-1".into()], dx: 3.0, dy: 4.0, phase: Some("stream".into()), reason: None, free: false }),
        LayoutCommand::RotateSelection(semio_s_artifact_layout_layout_editor_commands::gumball::RotateSelection { ids: vec!["frame-1".into()], angle: 0.25, phase: None, reason: None }),
        LayoutCommand::ScaleSelection(semio_s_artifact_layout_layout_editor_commands::gumball::ScaleSelection { ids: vec!["frame-1".into()], sx: 1.5, sy: 1.25, phase: Some("abort".into()), reason: Some("captureLost".into()) }),
        LayoutCommand::PatchDocument(semio_s_artifact_layout_layout_editor_commands::patch_document::PatchDocument { field: "name".into(), value: "Press sheet".into() }),
        LayoutCommand::StreamTranslateSelection(semio_s_artifact_layout_layout_editor_commands::gumball::TranslateSelection { ids: vec!["frame-1".into()], dx: 3.0, dy: 4.0, phase: Some("stream".into()), reason: None, free: false }),
        LayoutCommand::StreamRotateSelection(semio_s_artifact_layout_layout_editor_commands::gumball::RotateSelection { ids: vec!["frame-1".into()], angle: 0.25, phase: Some("stream".into()), reason: None }),
        LayoutCommand::StreamScaleSelection(semio_s_artifact_layout_layout_editor_commands::gumball::ScaleSelection { ids: vec!["frame-1".into()], sx: 1.5, sy: 1.25, phase: Some("stream".into()), reason: None }),
        LayoutCommand::AbortTransform(semio_s_artifact_layout_layout_editor_commands::gumball::TranslateSelection { ids: vec!["frame-1".into()], dx: 0.0, dy: 0.0, phase: Some("abort".into()), reason: Some("captureLost".into()), free: false }),
        LayoutCommand::ZoomToPage(semio_s_artifact_layout_layout_editor_commands::zoom_to_page::ZoomToPage { surface_id: Some("layout.play.blueprint".into()) }),
        LayoutCommand::ZoomToSelection(semio_s_artifact_layout_layout_editor_commands::zoom_to_selection::ZoomToSelection { surface_id: None }),
        LayoutCommand::SetWindowOption(semio_s_artifact_layout_layout_editor_commands::set_window_option::SetWindowOption { surface_id: None, option: "guides".into(), enabled: false }),
        LayoutCommand::SetTransformHandle(semio_s_artifact_layout_layout_editor_commands::set_transform_handle::SetTransformHandle { handle: "move".into(), enabled: true }),
        LayoutCommand::ClearPageDrawing(semio_s_artifact_layout_layout_editor_commands::clear_page_drawing::ClearPageDrawing { page_id: "page-1".into() }),
        LayoutCommand::CreatePageDrawing(semio_s_artifact_layout_layout_editor_commands::create_page_drawing::CreatePageDrawing { page_id: "page-1".into() }),
        LayoutCommand::NudgeSelection(semio_s_artifact_layout_layout_editor_commands::nudge_selection::NudgeSelection { direction: "left".into(), large: true }),
        LayoutCommand::DuplicateSelection(semio_s_artifact_layout_layout_editor_commands::duplicate_selection::DuplicateSelection {}),
        LayoutCommand::AlignSelection(semio_s_artifact_layout_layout_editor_commands::align_selection::AlignSelection { edge: "left".into() }),
        LayoutCommand::DistributeSelection(semio_s_artifact_layout_layout_editor_commands::align_selection::DistributeSelection { axis: "horizontal".into() }),
        LayoutCommand::OrderSelection(semio_s_artifact_layout_layout_editor_commands::order_selection::OrderSelection { to: "front".into() }),
        LayoutCommand::FlagSelection(semio_s_artifact_layout_layout_editor_commands::flag_selection::FlagSelection { flag: "lock".into() }),
        LayoutCommand::ArrangePage(semio_s_artifact_layout_layout_editor_commands::arrange_page::ArrangePage { operation: "duplicate".into(), page_id: Some("page-1".into()) }),
        LayoutCommand::ZoomIn(semio_s_artifact_layout_layout_editor_commands::zoom_view::ZoomIn {}),
        LayoutCommand::ZoomOut(semio_s_artifact_layout_layout_editor_commands::zoom_view::ZoomOut {}),
        LayoutCommand::ZoomActual(semio_s_artifact_layout_layout_editor_commands::zoom_view::ZoomActual {}),
        LayoutCommand::PickImportFile(semio_s_artifact_layout_layout_editor_commands::pick_import_file::PickImportFile {}),
        LayoutCommand::SelectNextFrame(semio_s_artifact_layout_layout_editor_commands::select_frame::SelectNextFrame {}),
        LayoutCommand::SelectPreviousFrame(semio_s_artifact_layout_layout_editor_commands::select_frame::SelectPreviousFrame {}),
        LayoutCommand::PickImage(semio_s_artifact_layout_layout_editor_commands::pick_image::PickImage {}),
        LayoutCommand::ImportFile(semio_s_artifact_layout_layout_editor_commands::import_file::ImportFile { payload: "data:image/png;base64,AA==".into(), name: "photo.png".into(), x: Some(1.0), y: None, original: None, width: None, height: None }),
        LayoutCommand::SetPageFormat(semio_s_artifact_layout_layout_editor_commands::patch_page::page_format::SetPageFormat { format: "a4".into(), page_id: Some("page-1".into()) }),
        LayoutCommand::SetPageOrientation(semio_s_artifact_layout_layout_editor_commands::patch_page::page_format::SetPageOrientation { orientation: "landscape".into(), page_id: None }),
        LayoutCommand::FindNext(semio_s_artifact_layout_layout_editor_commands::find_text::FindNext { query: Some("a".into()), ..Default::default() }),
        LayoutCommand::FindPrevious(semio_s_artifact_layout_layout_editor_commands::find_text::FindPrevious::default()),
        LayoutCommand::ReplaceText(semio_s_artifact_layout_layout_editor_commands::find_text::ReplaceText { query: Some("a".into()), replacement: Some("b".into()), ..Default::default() }),
        LayoutCommand::ReplaceAllText(semio_s_artifact_layout_layout_editor_commands::find_text::ReplaceAllText { query: Some("a".into()), replacement: Some("b".into()), match_case: Some(true), whole_word: Some(false) }),
        LayoutCommand::SetFind(semio_s_artifact_layout_layout_editor_commands::find_text::SetFind { field: "replacement".into(), value: "b".into() }),
        LayoutCommand::CanvasDoubleClick(semio_s_artifact_layout_layout_editor_commands::text_edit::CanvasDoubleClick { x: 1.0, y: 2.0, width: 800.0, height: 600.0 }),
        LayoutCommand::EditText(semio_s_artifact_layout_layout_editor_commands::text_edit::EditText {}),
        LayoutCommand::TextEditInput(semio_s_artifact_layout_layout_editor_commands::text_edit::TextEditInput { id: "t".into(), value: "a".into(), refused: false, selection: vec![0, 1], revision: 0 }),
        LayoutCommand::TextEditCommit(semio_s_artifact_layout_layout_editor_commands::text_edit::TextEditCommit { id: "t".into(), selection: vec![0, 1] }),
        LayoutCommand::TextEditCancel(semio_s_artifact_layout_layout_editor_commands::text_edit::TextEditCancel { id: "t".into() }),
        LayoutCommand::StyleTextSelection(semio_s_artifact_layout_layout_editor_commands::text_edit::StyleTextSelection { style_id: Some("character-1".into()) }),
        LayoutCommand::ToggleBold(semio_s_artifact_layout_layout_editor_commands::text_edit::ToggleBold::default()),
        LayoutCommand::ToggleItalic(semio_s_artifact_layout_layout_editor_commands::text_edit::ToggleItalic::default()),
        LayoutCommand::ImportDocument(semio_s_artifact_layout_layout_editor_commands::import_document::ImportDocument { payload: "data:,".into(), name: "a.svg".into() }),
        LayoutCommand::ImportDocumentRequest(semio_s_artifact_layout_layout_editor_commands::import_document_request::ImportDocumentRequest {}),
        LayoutCommand::ExportJson(semio_s_artifact_layout_layout_editor_commands::export_json::ExportJson {}),
        LayoutCommand::GroupSelection(semio_s_artifact_layout_layout_editor_commands::group_selection::GroupSelection { ids: vec!["frame-1".into()] }),
        LayoutCommand::UngroupSelection(semio_s_artifact_layout_layout_editor_commands::group_selection::UngroupSelection { ids: Vec::new() }),
        LayoutCommand::LeaveGroup(semio_s_artifact_layout_layout_editor_commands::group_selection::LeaveGroup {}),
        LayoutCommand::RenamePageGroup(semio_s_artifact_layout_layout_editor_commands::group_selection::RenamePageGroup { page_id: "page-1".into(), group_id: "g1".into(), value: "Head".into() }),
        LayoutCommand::InsertPageNumber(semio_s_artifact_layout_layout_editor_commands::text_edit::InsertPageNumber::default()),
        LayoutCommand::InsertPageCount(semio_s_artifact_layout_layout_editor_commands::text_edit::InsertPageCount::default()),
    ]
}

//#region 🔖️ContextMenu
use semio_s_artifact_layout_layout_editor_panels::focus_preflight_issue::FocusPreflightIssue;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::LayoutBlueprintWindowConfigOwner;
use semio_s_artifact_layout_layout_editor::unit_tests::context::LayoutApp;
use semio_plugin::{ActionMeta, INTERACTION_SELECT_ACTION_ID, ViewModel, ViewWindowInstance, WindowConfigOwner};

async fn context_menu_json(app: &mut LayoutApp, surface: Option<semio_plugin::ContextMenuSurfaceTarget>) -> String {
    use semio_plugin::{ContextMenuRequest, PluginApp, UiMenuRef};
    let request = ContextMenuRequest { menu: UiMenuRef { id: "layout".into(), args: None }, surface, window_instance_id: None, point: None };
    serde_json::to_string(&app.context_menu(&request, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await).unwrap_or_default()
}

/// ⚖️ LAW: an empty blueprint canvas offers creation verbs and never delete-selection.
#[semio_framework_async_macros::async_test]
async fn context_menu_on_empty_canvas_offers_create_verbs_not_delete() {
    let mut app = layout_app_with_registry().await;
    let menu = context_menu_json(
        &mut app,
        Some(semio_plugin::ContextMenuSurfaceTarget {
            surface_id: semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_SURFACE_BLUEPRINT.into(),
            kind: "canvas2d".into(),
            hits: vec![],
            selection: vec![],
            text: None,
        }),
    )
    .await;
    assert!(menu.contains(r#""id":"addPage""#), "empty canvas should offer addPage: {menu}");
    assert!(menu.contains(r#""action":"addFrame""#), "empty canvas should offer addFrame kinds: {menu}");
    assert!(!menu.contains(r#""action":"deleteSelection""#), "empty canvas must not offer deleteSelection: {menu}");
    app.close_fixture();
}

/// ⚖️ LAW: a frame selection ends with delete-selection and clearSelection.
#[semio_framework_async_macros::async_test]
async fn context_menu_on_frame_selection_offers_delete_last() {
    let mut app = layout_app_with_registry().await;
    let frame_id = app.snapshot().expect("projection").pages[0].frames.first().map(|frame| frame.id().to_string()).unwrap_or_else(|| "frame-1".into());
    let menu = context_menu_json(
        &mut app,
        Some(semio_plugin::ContextMenuSurfaceTarget {
            surface_id: semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_SURFACE_BLUEPRINT.into(),
            kind: "canvas2d".into(),
            hits: vec![],
            selection: vec![semio_plugin::ContextMenuSelectionGroup { domain: semio_s_artifact_layout_layout_editor_commands::LAYOUT_GRANULARITY_ELEMENT.into(), ids: vec![frame_id] }],
            text: None,
        }),
    )
    .await;
    assert!(menu.contains(r#""action":"deleteSelection""#), "selection menu must include deleteSelection: {menu}");
    assert!(menu.contains(r#""action":"clearSelection""#), "selection menu must include clearSelection: {menu}");
    app.close_fixture();
}

/// ⚖️️ Page row actions address exactly one live canvas window.
#[semio_framework_async_macros::async_test]
async fn context_menu_on_page_row_routes_to_an_existing_canvas() {
    use semio_plugin::{ContextMenuRequest, PluginApp, UiMenuRef, ViewModel, ViewWindowInstance};
    use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::{blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT, preview::LAYOUT_PLAY_WINDOW_PREVIEW};

    let mut app = layout_app_with_registry().await;
    let page_id = app.snapshot().expect("projection").pages.first().expect("page").id.clone();
    let law: serde_json::Value = serde_json::from_str(include_str!("layout-menu-window.json")).unwrap();
    let request = ContextMenuRequest {
        menu: UiMenuRef { id: "layout".into(), args: None },
        surface: Some(semio_plugin::ContextMenuSurfaceTarget {
            surface_id: semio_s_artifact_layout_layout_editor_panels::document::LAYOUT_PLAY_BODY_ARTIFACT.into(),
            kind: "tree".into(),
            hits: vec![semio_plugin::ContextMenuHit { domain: "row".into(), id: format!("layout-document.page.{page_id}"), label: None }],
            selection: vec![],
            text: None,
        }),
        window_instance_id: None,
        point: None,
    };
    for row in law["pageRoutes"].as_array().unwrap() {
        let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.focused_window_id = row["focused"].as_str().map(String::from);
        view.window_id = row["addressed"].as_str().map(String::from);
        for (omission, id, kind) in [("omitPreview", "preview-second", LAYOUT_PLAY_WINDOW_PREVIEW), ("omitBlueprint", "blueprint-first", LAYOUT_PLAY_WINDOW_BLUEPRINT)] {
            if row[omission] != true {
                view.window_instances.push(ViewWindowInstance { id: id.into(), window_kind_id: kind.into() });
            }
        }
        if let Some(window) = view.window_id.clone() {
            view = view.for_window_instance(&window).expect("fixture canvas instance");
        }
        let menu = serde_json::to_string(&app.context_menu(&request, &view).await).unwrap();
        if let Some(window) = row["expected"].as_str() {
            assert!(menu.contains(r#""action":"setActivePage""#), "{menu}");
            assert!(menu.contains(&format!(r#""windowId":"{window}""#)), "{menu}");
            assert!(menu.contains(&format!(r#""pageId":"{page_id}""#)), "{menu}");
        } else {
            assert!(!menu.contains(r#""action":"setActivePage""#), "{menu}");
        }
        assert!(!menu.contains(r#""action":"deleteSelection""#), "{menu}");
    }
    app.close_fixture();
}

/// ⚖️️ Preview canvas menus cannot advertise Blueprint selection or editing commands.
#[semio_framework_async_macros::async_test]
async fn context_menu_on_preview_surface_has_no_editor_entries() {
    use semio_plugin::{ContextMenuRequest, PluginApp, UiMenuRef, ViewModel};
    use semio_s_artifact_layout_layout_editor_commands::{LAYOUT_GRANULARITY_ELEMENT, modes::edit::windows::preview::{LAYOUT_PLAY_SURFACE_PREVIEW, LAYOUT_PLAY_WINDOW_PREVIEW}};

    let mut app = layout_app_with_registry().await;
    let law: serde_json::Value = serde_json::from_str(include_str!("layout-menu-window.json")).unwrap();
    for row in law["previewMenu"].as_array().unwrap() {
        let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        if row["activePreview"] == true {
            view.active_window_kind_id = Some(LAYOUT_PLAY_WINDOW_PREVIEW.into());
        }
        let surface_id = if row["surface"] == "semantic-preview" { LAYOUT_PLAY_SURFACE_PREVIEW } else { "window:preview-second" };
        let ids = row["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect::<Vec<_>>();
        let selection = if ids.is_empty() { vec![] } else { vec![semio_plugin::ContextMenuSelectionGroup { domain: LAYOUT_GRANULARITY_ELEMENT.into(), ids }] };
        let request = ContextMenuRequest {
            menu: UiMenuRef { id: "layout".into(), args: None },
            surface: Some(semio_plugin::ContextMenuSurfaceTarget {
                surface_id: surface_id.into(),
                kind: "canvas2d".into(),
                hits: vec![],
                selection,
                text: None,
            }),
            window_instance_id: None,
            point: None,
        };
        let menu = serde_json::to_string(&app.context_menu(&request, &view).await).unwrap();
        for action in ["selectAll", "clearSelection", "addFrame", "deleteSelection", "copy", "cut", "paste"] {
            assert!(!menu.contains(&format!(r#""action":"{action}""#)), "{menu}");
        }
    }
    app.close_fixture();
}

/// ⚖️ LAW: multi-frame selection uses a plural delete label and still exposes clipboard verbs.
#[semio_framework_async_macros::async_test]
async fn context_menu_on_multi_frame_selection_offers_plural_delete() {
    let mut app = layout_app_with_registry().await;
    let frames = app.snapshot().expect("projection").pages[0].frames.iter().take(2).map(|frame| frame.id().to_string()).collect::<Vec<_>>();
    assert_eq!(frames.len(), 2, "demo document must expose two frames on page 1");
    let menu = context_menu_json(
        &mut app,
        Some(semio_plugin::ContextMenuSurfaceTarget {
            surface_id: semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_SURFACE_BLUEPRINT.into(),
            kind: "canvas2d".into(),
            hits: vec![],
            selection: vec![semio_plugin::ContextMenuSelectionGroup { domain: semio_s_artifact_layout_layout_editor_commands::LAYOUT_GRANULARITY_ELEMENT.into(), ids: frames }],
            text: None,
        }),
    )
    .await;
    assert!(menu.contains(r#""action":"deleteSelection""#), "multi selection must delete: {menu}");
    assert!(menu.contains("frames") || menu.contains("Rahmen"), "multi selection label should mention frames: {menu}");
    app.close_fixture();
}

/// ⚖️ LAW: a links-tree row hit offers interactionSelect over referencing image frames.
#[semio_framework_async_macros::async_test]
async fn context_menu_on_link_row_offers_select_linked_frames() {
    let mut app = layout_app_with_registry().await;
    let link_id = app.snapshot().expect("projection").links.first().map(|link| link.id.clone()).expect("demo link");
    let menu = context_menu_json(
        &mut app,
        Some(semio_plugin::ContextMenuSurfaceTarget {
            surface_id: semio_s_artifact_layout_layout_editor_panels::document::LAYOUT_PLAY_BODY_ARTIFACT.into(),
            kind: "tree".into(),
            hits: vec![semio_plugin::ContextMenuHit { domain: "row".into(), id: format!("layout-document.link.{link_id}"), label: None }],
            selection: vec![],
            text: None,
        }),
    )
    .await;
    assert!(menu.contains(INTERACTION_SELECT_ACTION_ID), "link row must select referencing frames: {menu}");
    assert!(menu.contains("frame-image-1"), "link row must target the demo image frame: {menu}");
    app.close_fixture();
}

/// ⚖️ LAW: a preflight issue row hit offers focusPreflightIssue with the issue payload.
#[semio_framework_async_macros::async_test]
async fn context_menu_on_preflight_row_addresses_one_available_layout_window() {
    let mut app = layout_app_with_registry().await;
    let snapshot = app.snapshot().expect("projection");
    let labels = layout_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let (row_id, issue) = semio_s_artifact_layout_layout_editor_panels::preflight::preflight_rows(run_layout_preflight(&snapshot, &labels)).into_iter().next().expect("demo preflight issue");
    let request = semio_plugin::ContextMenuRequest {
        menu: semio_plugin::UiMenuRef { id: "layout".into(), args: None },
        surface: Some(semio_plugin::ContextMenuSurfaceTarget {
            surface_id: LAYOUT_PLAY_BODY_PREFLIGHT.into(),
            kind: "tree".into(),
            hits: vec![semio_plugin::ContextMenuHit { domain: "row".into(), id: row_id, label: None }],
            selection: Vec::new(),
            text: None,
        }),
        window_instance_id: None,
        point: None,
    };
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧱️create-layout-app/🧪️tests/🔣️.json")).expect("ownership fixture");
    for row in fixture["preflightTargets"].as_array().unwrap() {
        let view = ViewModel {
            focused_window_id: row["focused"].as_str().map(str::to_owned),
            window_instances: row["windows"].as_array().unwrap().iter().map(|window| ViewWindowInstance {
                id: window[0].as_str().unwrap().to_owned(),
                window_kind_id: window[1].as_str().unwrap().to_owned(),
            }).collect(),
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        };
        let menu = serde_json::to_string(&app.context_menu(&request, &view).await).expect("preflight menu");
        assert_eq!(menu.contains(r#""action":"focusPreflightIssue""#), row["target"].is_string(), "{menu}");
        if let Some(window) = row["target"].as_str() {
            assert!(menu.contains(&format!(r#""windowId":"{window}""#)), "{menu}");
            assert!(menu.contains(&issue.code), "{menu}");
        }
    }
    app.close_fixture();
}

/// ⚖️ LAW: right-clicking an unselected frame hit offers Select before create verbs.
#[semio_framework_async_macros::async_test]
async fn context_menu_on_frame_hit_without_selection_offers_select() {
    let mut app = layout_app_with_registry().await;
    let frame_id = "frame-1".to_string();
    let menu = context_menu_json(
        &mut app,
        Some(semio_plugin::ContextMenuSurfaceTarget {
            surface_id: semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_SURFACE_BLUEPRINT.into(),
            kind: "canvas2d".into(),
            hits: vec![semio_plugin::ContextMenuHit { domain: semio_s_artifact_layout_layout_editor_commands::LAYOUT_GRANULARITY_ELEMENT.into(), id: frame_id.clone(), label: None }],
            selection: vec![],
            text: None,
        }),
    )
    .await;
    assert!(menu.contains(r#""id":"select-hit""#), "frame hit must offer select: {menu}");
    assert!(menu.contains(INTERACTION_SELECT_ACTION_ID), "select must dispatch interactionSelect: {menu}");
    app.close_fixture();
}

/// ⚖️ LAW: a single text-frame selection adds a same-kind create row in the create group.
#[semio_framework_async_macros::async_test]
async fn context_menu_on_text_frame_selection_offers_same_kind_create() {
    let mut app = layout_app_with_registry().await;
    let frame_id = "frame-text-1".to_string();
    let menu = context_menu_json(
        &mut app,
        Some(semio_plugin::ContextMenuSurfaceTarget {
            surface_id: semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_SURFACE_BLUEPRINT.into(),
            kind: "canvas2d".into(),
            hits: vec![],
            selection: vec![semio_plugin::ContextMenuSelectionGroup { domain: semio_s_artifact_layout_layout_editor_commands::LAYOUT_GRANULARITY_ELEMENT.into(), ids: vec![frame_id] }],
            text: None,
        }),
    )
    .await;
    assert!(menu.contains(r#""id":"add-text-frame""#), "text selection must offer add text frame: {menu}");
    assert!(menu.contains(r#""kind":"text""#), "create row must target text frames: {menu}");
    app.close_fixture();
}

/// ⚖️ LAW: when the surface carries no selection, the live interaction snapshot supplies element ids.
#[semio_framework_async_macros::async_test]
async fn context_menu_uses_live_interaction_when_surface_selection_empty() {
    let mut app = layout_app_with_registry().await;
    let frame_id = app.snapshot().expect("projection").pages[0].frames.first().expect("frame").id().to_string();
    let view = ViewModel { window_instances: vec![ViewWindowInstance { id: "layout-blueprint".into(), window_kind_id: LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let meta = ActionMeta { view_state: Some(std::sync::Arc::new(view.for_window_instance("layout-blueprint").expect("blueprint window instance"))), ..artifact_app_laws::meta("local") };
    app.bind_instance_id(meta.instance_id).await;
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &LayoutCommand::FocusPreflightIssue(FocusPreflightIssue { object_id: Some(frame_id.clone()), page_id: Some("page-1".into()) }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("select frame");
    artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("focus settles");
    let menu = context_menu_json(
        &mut app,
        Some(semio_plugin::ContextMenuSurfaceTarget {
            surface_id: semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_SURFACE_BLUEPRINT.into(),
            kind: "canvas2d".into(),
            hits: vec![],
            selection: vec![],
            text: None,
        }),
    )
    .await;
    assert!(menu.contains(r#""action":"deleteSelection""#), "live interaction selection must drive delete menu: {menu}");
    app.close_fixture();
}
//#endregion 🔖️ContextMenu
//#endregion 🔖️CommandSurface

//#region 🔖️ActionBridge
/// 🌉️ Every command row the shells reach by action id must decode through `command_from_action`
/// (camelCase host keys → the payloads' own snake_case `FromValue` names), and its `command_id`
/// must round-trip — the boundary that was missing entirely before ticket
/// 26/09/16/LAYOUT-PLUGIN-END-TO-END (every shell action was refused as "not framework-reserved").
#[test]
fn command_from_action_round_trips_every_command_id() {
    for command in every_command() {
        let id = command.command_id();
        let args = semio_framework_value::ToValue::to_value(&command);
        let payload = match &args {
            semio_framework_value::DslValue::Object(entries) if entries.len() == 1 => entries[0].1.clone(),
            other => other.clone(),
        };
        let mut camel = camel_case_keys(&payload);
        if matches!(id, "canvasDragOver" | "canvasDrop") {
            let DslValue::Object(entries) = &mut camel else { panic!("catalogue payload object") };
            let index = entries.iter().position(|(key, _)| key == "kind").expect("typed catalogue kind");
            let (_, kind) = entries.remove(index);
            if id == "canvasDrop" {
                entries.push(("dragData".into(), DslValue::String(semio_framework_pack_json::to_json_string(&DslValue::Object(vec![("kind".into(), kind)])))));
            } else {
                let DslValue::String(kind) = kind else { panic!("typed catalogue kind text") };
                entries.push(("types".into(), DslValue::Array(vec![DslValue::String("application/x-semio-catalogue-item".into()), DslValue::String(format!("application/x-semio-catalogue-kind.{kind}"))])));
            }
        }
        let bridged = LayoutPlayApp::command_from_action(id, &mut Some((camel).clone()), &mut None).unwrap_or_else(|error| panic!("action {id} failed to bridge: {}", error.message));
        assert_eq!(bridged.command_id(), id, "command_id mismatch for action {id}");
        assert_eq!(bridged, command, "payload drifted through the bridge for action {id}");
    }
    assert!(LayoutPlayApp::command_from_action("nonsense", &mut None, &mut None).is_err());
}

/// 🐫️ The shell's spelling of the payload keys.
fn camel_case_keys(value: &semio_framework_value::DslValue) -> semio_framework_value::DslValue {
    match value {
        semio_framework_value::DslValue::Object(entries) => semio_framework_value::DslValue::Object(
            entries
                .iter()
                .map(|(key, value)| {
                    let mut camel = String::new();
                    let mut upper = false;
                    for ch in key.chars() {
                        if ch == '_' { upper = true; } else if upper { camel.push(ch.to_ascii_uppercase()); upper = false; } else { camel.push(ch); }
                    }
                    (camel, value.clone())
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

/// 🧱️ The host's control contracts (JSON floats, numeric `value`s, flat camera poses, palette
/// defaults) reach the same rows.
#[test]
fn command_from_action_bridges_host_control_contracts() {
    use semio_s_artifact_layout_layout_model::LayoutCamera;
    let args = |json: serde_json::Value| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&json.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture JSON"));
    assert_eq!(
        LayoutPlayApp::command_from_action("addFrame", &mut Some((args(serde_json::json!({ "kind": "text", "x": 12, "y": 24.5 }))).clone()), &mut None).expect("addFrame bridge"),
        LayoutCommand::AddFrame(semio_s_artifact_layout_layout_editor_commands::add_frame::AddFrame { kind: "text".into(), x: Some(12.0), y: Some(24.5), page_id: None })
    );
    assert_eq!(LayoutPlayApp::command_from_action("addFrame", &mut None, &mut None).expect("addFrame default kind"), LayoutCommand::AddFrame(semio_s_artifact_layout_layout_editor_commands::add_frame::AddFrame { kind: "rect".into(), x: None, y: None, page_id: None }));
    assert_eq!(LayoutPlayApp::command_from_action("addPage", &mut Some((args(serde_json::json!({ "windowId": "layout-blueprint" }))).clone()), &mut None).expect("addPage ignores window keys"), LayoutCommand::AddPage(semio_s_artifact_layout_layout_editor_commands::add_page::AddPage { after_page_id: None }));
    assert_eq!(
        LayoutPlayApp::command_from_action("patchFrame", &mut Some((args(serde_json::json!({ "frameId": "frame-1", "field": "columns", "value": 2 }))).clone()), &mut None).expect("patchFrame bridge"),
        LayoutCommand::PatchFrame(semio_s_artifact_layout_layout_editor_commands::patch_frame::PatchFrame { frame_id: "frame-1".into(), page_id: None, field: "columns".into(), value: "2".into() })
    );
    assert_eq!(
        LayoutPlayApp::command_from_action("patchPage", &mut Some((args(serde_json::json!({ "pageId": "page-1", "field": "width", "value": "300" }))).clone()), &mut None).expect("patchPage bridge"),
        LayoutCommand::PatchPage(semio_s_artifact_layout_layout_editor_commands::patch_page::PatchPage { page_id: Some("page-1".into()), field: "width".into(), value: "300".into() })
    );
    assert_eq!(
        LayoutPlayApp::command_from_action("setActivePage", &mut Some((args(serde_json::json!({ "pageId": "page-2" }))).clone()), &mut None).expect("setActivePage bridge"),
        LayoutCommand::SetActivePage(semio_s_artifact_layout_layout_editor_commands::set_active_page::SetActivePage { page_id: "page-2".into() })
    );
    assert_eq!(
        LayoutPlayApp::command_from_action("setCamera", &mut Some((args(serde_json::json!({ "surfaceId": "layout.play.blueprint", "x": 1, "y": 2, "zoom": 1.5 }))).clone()), &mut None).expect("flat camera bridge"),
        LayoutCommand::SetCamera(semio_s_artifact_layout_layout_editor_commands::set_camera::SetCamera { surface_id: Some("layout.play.blueprint".into()), camera: LayoutCamera { x: 1.0, y: 2.0, zoom: 1.5 } })
    );
    assert_eq!(
        LayoutPlayApp::command_from_action("canvasPointerDown", &mut Some((args(serde_json::json!({ "surfaceId": "layout.play.blueprint", "button": 0, "shiftKey": true, "x": 10, "y": 20, "width": 800, "height": 600 }))).clone()), &mut None).expect("pointer down bridge"),
        LayoutCommand::CanvasPointerDown(semio_s_artifact_layout_layout_editor_commands::canvas_pointer_down::CanvasPointerDown { surface_id: Some("layout.play.blueprint".into()), button: 0, extend: true, x: 10.0, y: 20.0, width: 800.0, height: 600.0, ..Default::default() })
    );
    assert!(LayoutPlayApp::command_from_action("patchFrame", &mut Some((args(serde_json::json!({ "field": "fill" }))).clone()), &mut None).is_err(), "a required field must not be defaulted silently");
}
//#endregion 🔖️ActionBridge

//#region 🔖️ManifestSanity
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let json = serde_json::to_string(&create_layout_app()).expect("app definition json");
    for id in [LAYOUT_PLAY_WINDOW_BLUEPRINT, LAYOUT_PLAY_WINDOW_PREVIEW] {
        assert!(json.contains(id), "window kind {id} missing from the manifest: {json}");
    }
    assert!(json.contains(semio_s_artifact_layout_layout_editor_commands::modes::edit::LAYOUT_PLAY_MODE_EDIT), "mode missing from the manifest");
    for body in [LAYOUT_PLAY_BODY_ARTIFACT, LAYOUT_PLAY_BODY_CATALOGUE, LAYOUT_PLAY_BODY_INSPECTION, LAYOUT_PLAY_BODY_PREFLIGHT] {
        assert!(json.contains(body), "panel body {body} missing from the manifest");
    }
    assert!(json.contains("2d.layout"), "artifact kind missing from the manifest");
}

#[semio_framework_async_macros::async_test]
async fn shared_authoring_uses_app_commands_and_gestures_use_blueprint_actions() {
    let definition = create_layout_app();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧱️create-layout-app/🧪️tests/🔣️.json")).expect("ownership fixture");
    let resolve = |window_id: &str| -> Vec<String> {
        let window = definition.window_kinds.iter().find(|window| window.id == window_id).unwrap();
        semio_plugin::resolve_window_actions(&definition, window).into_iter().map(|action| action.id.clone()).collect()
    };
    let blueprint_actions = resolve(fixture["window"].as_str().unwrap());
    let preview_actions = resolve(LAYOUT_PLAY_WINDOW_PREVIEW);
    for action in fixture["actions"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()) {
        assert!(blueprint_actions.iter().any(|id| id == action), "Blueprint must expose {action}");
        assert!(!preview_actions.iter().any(|id| id == action), "Preview excludes Blueprint gesture {action}");
    }
    for action in fixture["inputActions"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()) {
        assert!(blueprint_actions.iter().any(|id| id == action), "Blueprint must expose {action}");
        assert!(!preview_actions.iter().any(|id| id == action), "Preview excludes Blueprint input {action}");
        assert!(definition.commands.iter().all(|row| row.id != action), "{action} is a window action, never an app command");
    }
    let commands = fixture["commands"].as_array().unwrap().iter().map(|id| id.as_str().unwrap());
    for command in commands.chain(["exportPng", "exportPdf"]) {
        assert!(definition.commands.iter().any(|row| row.id == command), "App must declare {command} as a command");
        assert!(!blueprint_actions.iter().chain(&preview_actions).any(|id| id == command), "Command {command} must be app-scoped");
    }
    assert!(blueprint_actions.iter().any(|id| id == "setCamera") && preview_actions.iter().any(|id| id == "setCamera"));
}

//#endregion 🔖️ManifestSanity

//#region 🔖️CrossCutting
#[semio_framework_async_macros::async_test]
async fn sample_fixture_parses() {
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::parse_dsl(semio_s_artifact_layout_layout_model::io::text::snapshot::LAYOUT_SAMPLE_TEXT).expect("sample fixture");
    assert_eq!(doc.schema, semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA);
    assert!(!doc.pages.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_renders_a_diagnostic_instead_of_panicking() {
    let mut app = layout_app().await;
    assert!(render(&mut app, "layout.play.nope").await.contains("Unknown body"));
}

#[semio_framework_async_macros::async_test]
async fn window_engagements_cover_both_windows() {
    let mut app = layout_app().await;
    for window_id in [LAYOUT_PLAY_WINDOW_BLUEPRINT, LAYOUT_PLAY_WINDOW_PREVIEW] {
        let view = semio_plugin::ViewModel {
            window_id: Some(window_id.into()),
            window_instances: vec![semio_plugin::ViewWindowInstance { id: window_id.into(), window_kind_id: window_id.into() }],
            ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        };
        let engagements = app.window_engagements(&view).await;
        let engagement = engagements.get(window_id).unwrap_or_else(|| panic!("{window_id} engagement"));
        let status = engagement.status.as_ref().and_then(|rows| rows.first()).unwrap_or_else(|| panic!("{window_id} status"));
        assert!(status.text.contains("Page"), "{window_id} status must name the active page: {}", status.text);
        let page = &app.snapshot().expect("projection").pages[0];
        assert_eq!(status.text, page.name, "{window_id} status shows the page name once, never the raw id {}", page.id);
        assert!(!status.text.starts_with("Page Page"), "{}", status.text);
        assert!(engagement.input.is_none());
        assert!(engagement.possible_engagements.is_none());
    }
}

#[test]
fn the_active_page_text_is_the_name_else_the_one_based_number() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut second = document.pages[0].clone();
    second.id = "page-second".into();
    second.name = "  ".into();
    document.pages.push(second);
    let number = document.pages.len();
    let labels = |locale| semio_s_artifact_layout_layout_editor_panels::terminology::layout_labels(&semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native));
    let text = |document: &semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot, id: &str| semio_s_artifact_layout_layout_editor::unit_tests::layout_active_page_text(document, id, labels(semio_ui_locale::Locale::En));
    assert_eq!(text(&document, "page-second").as_deref(), Some(format!("Page {number}").as_str()));
    assert_eq!(semio_s_artifact_layout_layout_editor::unit_tests::layout_active_page_text(&document, "page-second", labels(semio_ui_locale::Locale::De)).as_deref(), Some(format!("Seite {number}").as_str()));
    assert_eq!(text(&document, &document.pages[0].id.clone()).as_deref(), Some(document.pages[0].name.as_str()));
    assert_eq!(text(&document, "stale").as_deref(), Some(document.pages[0].name.as_str()));
    document.pages.clear();
    assert_eq!(text(&document, "page-second"), None);
}

#[test]
fn a_canvas_verb_outside_a_blueprint_window_is_a_localized_fault() {
    use semio_s_artifact_layout_layout_editor::unit_tests::blueprint_required_fault;
    use semio_s_artifact_layout_layout_editor_commands::faults::BLUEPRINT_REQUIRED_FAULT;
    let notices = LayoutPlayApp::fault_notices();
    assert!(notices.iter().any(|(code, _)| *code == BLUEPRINT_REQUIRED_FAULT));
    assert!(semio_framework::validate_fault_notices(&semio_framework::fault_notice_definitions(notices)).is_empty());
    assert_eq!(blueprint_required_fault().code.as_str(), BLUEPRINT_REQUIRED_FAULT);
}

#[test]
fn every_layout_fault_has_an_english_and_a_german_notice() {
    let notices = LayoutPlayApp::fault_notices();
    for fault in semio_s_artifact_layout_layout_editor_commands::faults::NOTICES {
        let notice = notices.iter().find(|(code, _)| *code == fault.code).unwrap_or_else(|| panic!("{} has no registered notice", fault.code));
        assert_eq!(notice.1.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), fault.en);
        assert_eq!(notice.1.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De), fault.de);
        assert_eq!(fault.fault().code.as_str(), fault.code);
    }
    assert!(semio_framework::validate_fault_notices(&semio_framework::fault_notice_definitions(notices)).is_empty());
}

#[test]
fn the_verb_scope_fixture_lists_which_verbs_each_window_kind_admits() {
    use semio_s_artifact_layout_layout_editor::unit_tests::{window_refuses, LAYOUT_RETAINED_TOOL_IDS};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-scope.json")).unwrap();
    let kinds = fixture["windowKinds"].as_object().unwrap();
    assert_eq!(kinds["blueprint"], LAYOUT_PLAY_WINDOW_BLUEPRINT);
    assert_eq!(kinds["preview"], semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW);
    let rows = fixture["verbs"].as_array().unwrap();
    for id in LAYOUT_RETAINED_TOOL_IDS {
        assert!(rows.iter().any(|row| row["verb"] == *id), "{id} is missing from the window scope fixture");
    }
    for row in rows {
        let verb = row["verb"].as_str().unwrap();
        for (kind, window_kind) in kinds {
            let expected = match row[kind.as_str()].as_str().unwrap() { "refused" => true, "accepted" => false, other => panic!("unknown outcome {other}") };
            assert_eq!(window_refuses(verb, window_kind.as_str()), expected, "{verb} addressed to {kind}");
        }
    }
}

#[test]
fn the_preview_window_offers_no_selection_action_and_blueprint_keeps_them_all() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-scope.json")).unwrap();
    let definition = create_layout_app();
    for (kind, window_kind) in fixture["windowKinds"].as_object().unwrap().iter().filter(|(_, id)| id.is_string()) {
        let Some(expected) = fixture["windowActions"].get(kind.as_str()) else { continue };
        let window = definition.window_kinds.iter().find(|window| window.id == window_kind.as_str().unwrap()).unwrap();
        let offered: Vec<String> = semio_plugin::resolve_window_actions(&definition, window).into_iter().map(|action| action.id.clone()).collect();
        for id in expected["present"].as_array().unwrap() {
            assert!(offered.iter().any(|offered| offered == id.as_str().unwrap()), "{kind} must offer {id}");
        }
        for id in expected["absent"].as_array().unwrap() {
            assert!(!offered.iter().any(|offered| offered == id.as_str().unwrap()), "{kind} must not offer {id}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn selection_dispatches_addressed_to_the_preview_window_refuse_with_a_coded_fault() {
    use semio_plugin::artifact_app_laws::{dispatch_fixture_action, fixture_identity, settle_framework_reserved_admission, settle_registered_typed_operation};
    use semio_s_artifact_layout_layout_editor::unit_tests::context::{window_meta, INSTANCE, PREVIEW_WINDOW, WINDOW};
    use semio_s_artifact_layout_layout_editor_commands::{layout_hover_action_args, layout_select_action_args, LAYOUT_GRANULARITY_ELEMENT, LAYOUT_INTERACTION_ELEMENTS};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-scope.json")).unwrap();
    let domain = serde_json::json!({ "domainId": LAYOUT_INTERACTION_ELEMENTS });
    let with = |key: &str, value: &str| { let mut args = domain.clone(); args[key] = value.into(); DslValue::from(&args) };
    let args = |verb: &str| match verb {
        "interactionSelect" => Some(layout_select_action_args(&[], "replace")),
        "interactionHover" => Some(layout_hover_action_args(None)),
        "setSelectionMode" => Some(with("mode", "single")),
        "setInteractionGranularity" => Some(with("granularityId", LAYOUT_GRANULARITY_ELEMENT)),
        _ => None,
    };
    let mut app = layout_app_with_registry().await;
    for verb in fixture["selectionVerbs"].as_array().unwrap().iter().map(|verb| verb.as_str().unwrap()) {
        for (window, refused) in [(PREVIEW_WINDOW, true), (WINDOW, false)] {
            let outcome = match dispatch_fixture_action(&mut app.0, verb, args(verb), &window_meta(window), &mut fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await {
                Err(failure) => format!("{failure:?}"),
                Ok(admitted) => match settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await {
                    Err(failure) => format!("{failure:?}"),
                    Ok(_) => {
                        settle_registered_typed_operation(&mut app.0, INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx()).await.expect("settles");
                        String::new()
                    }
                },
            };
            assert_eq!(outcome.contains("interaction.window-without-selection"), refused, "{verb} addressed to {window}: {outcome}");
        }
    }
    app.close_fixture();
}

#[test]
fn commands_without_their_window_or_selection_refuse_with_a_coded_fault() {
    use semio_s_artifact_layout_layout_editor_commands::{canvas_drag_over::CanvasDragOver, delete_selection, set_active_page, set_camera, set_window_option};
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let config = semio_s_artifact_layout_layout_editor_commands::config::LayoutConfig::default();
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };
    let code = |result: Result<semio_plugin::Emit<_, _>, semio_plugin::Fault>| result.err().expect("refused").code.as_str().to_owned();
    assert_eq!(code(set_active_page::handle(&set_active_page::SetActivePage { page_id: "page-1".into() }, &doc, &cfg)), "layout.window.required");
    assert_eq!(code(set_camera::handle(&set_camera::SetCamera { surface_id: None, camera: semio_s_artifact_layout_layout_model::LayoutCamera { x: 0.0, y: 0.0, zoom: 1.0 } }, &doc, &cfg)), "layout.window.required");
    assert_eq!(code(set_window_option::handle(&set_window_option::SetWindowOption { surface_id: None, option: set_window_option::SHOW_GUIDES.into(), enabled: true }, &doc, &cfg)), "layout.window.required");
    assert_eq!(code(delete_selection::handle(&delete_selection::DeleteSelection {}, &doc, &cfg)), "layout.selection.required");
    let over = |surface: &str| CanvasDragOver { surface_id: Some(surface.into()), kind: "rect".into(), x: 1.0, y: 1.0, width: 100.0, height: 100.0 };
    assert_eq!(code(semio_s_artifact_layout_layout_editor_commands::canvas_drag_over::handle(&over("layout.play.preview"), &doc, &cfg)), "layout.window.blueprint-required");
    assert!(semio_s_artifact_layout_layout_editor_commands::canvas_drag_over::handle(&over("layout.play.blueprint"), &doc, &cfg).is_ok());
}

#[test]
fn the_add_page_bridge_carries_the_page_it_follows() {
    assert_eq!(
        LayoutPlayApp::command_from_action("addPage", &mut Some(serde_json::json!({ "afterPageId": "page-1" }).into()), &mut None).expect("addPage names its page"),
        LayoutCommand::AddPage(semio_s_artifact_layout_layout_editor_commands::add_page::AddPage { after_page_id: Some("page-1".into()) })
    );
}

#[semio_framework_async_macros::async_test]
async fn registry_backed_add_frame_emits_operation() {
    let mut app = layout_app_with_registry().await;
    let before = app.snapshot().expect("projection").pages[0].frames.len();
    dispatch(&mut app, LayoutCommand::AddFrame(semio_s_artifact_layout_layout_editor_commands::add_frame::AddFrame { kind: "rect".into(), x: None, y: None, page_id: None })).await;
    assert_eq!(app.snapshot().expect("projection").pages[0].frames.len(), before + 1);
}

#[semio_framework_async_macros::async_test]
async fn registry_backed_pointer_move_is_view_only() {
    let mut app = layout_app_with_registry().await;
    let (sx, sy) = test_screen_point(0.0, 0.0, 1.0, 800.0, 600.0, 156.0, 220.0);
    let result = dispatch(&mut app, LayoutCommand::CanvasPointerMove(semio_s_artifact_layout_layout_editor_commands::canvas_pointer_move::CanvasPointerMove { surface_id: Some(LAYOUT_PLAY_SURFACE_BLUEPRINT.into()), x: sx, y: sy, width: 800.0, height: 600.0, samples: Vec::new(), ..Default::default() })).await;
    assert!(result.mutations.is_empty(), "View action must not emit document operations");
}
//#endregion 🔖️CrossCutting

//#region 🔖️MediaPorts
#[semio_framework_async_macros::async_test]
async fn direct_layout_out_reducer_is_fail_closed_for_runtime_job_interception() {
    let app = layout_app().await;
    let document = app.snapshot().expect("projection");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    assert!(matches!(LayoutPlayApp::export_media("layout:out", &doc), Err(MediaError::NotImplemented)));
}

#[semio_framework_async_macros::async_test]
async fn export_media_document_out_round_trips_through_pack() {
    let app = layout_app().await;
    let document = app.snapshot().expect("projection");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let media = LayoutPlayApp::export_media("artifact:out", &doc).expect("export document:out");
    let MediaPayload::Structured { schema, json } = media.payload else { panic!("expected structured payload") };
    assert_eq!(schema, semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA);
    let bytes = store::pack_rt::pack_value_from_base64(&json).expect("decode base64 pack");
    let decoded = <LayoutSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("decode pack");
    assert_eq!(decoded, document);
}

#[semio_framework_async_macros::async_test]
async fn import_media_fields_in_sets_typed_dictionary() {
    let mut app = layout_app().await;
    let media = Media { media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, payload: MediaPayload::Intrinsic { schema: "form.dictionary".into(), value: semio_framework_value::DslValue::Object(vec![("name".into(),semio_framework_value::DslValue::String("Ada".into()))]) } };
    semio_plugin::artifact_app_laws::import_media(&mut app.0, "fields:in", media, &artifact_app_laws::meta("local"), app.1.cx()).await.expect("import fields:in");
    artifact_app_laws::settle_registered_typed_operation(&mut app.0, context::INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("import fields:in settles");
    let document = app.snapshot().expect("projection");
    assert_eq!(document.data_fields,Some(semio_framework_value_dictionary::QuestionDictionary{entries:vec![semio_framework_value_dictionary::QuestionDictionaryEntry{question_id:"name".into(),value:semio_framework_value::DslValue::String("Ada".into())}]}));
}

#[semio_framework_async_macros::async_test]
async fn layout_io_exposes_declared_ports() {
    let io = LayoutPlayApp::io().expect("layout declares io");
    assert!(io.ports.iter().any(|port| port.id == "fields:in"));
    assert!(io.ports.iter().any(|port| port.id == "layout:out"));
}

#[semio_framework_async_macros::async_test]
async fn layout_io_declares_fields_in_and_layout_out_ports() {
    let io = semio_s_artifact_layout_layout_engine::layout_io();
    assert_eq!(io.artifact_schema, "layout.layout");
    assert_eq!(io.artifact.id, "2d.layout");
    let fields_in = io.ports.iter().find(|port| port.id == "fields:in").expect("fields:in declared");
    assert_eq!(fields_in.direction, semio_plugin::MediaPortDirection::In);
    assert_eq!(fields_in.kind_id.as_deref(), Some("form.dictionary"));
    assert_eq!(fields_in.multiplicity, semio_framework::PortMultiplicity::One);
    let layout_out = io.ports.iter().find(|port| port.id == "layout:out").expect("layout:out declared");
    assert_eq!(layout_out.direction, semio_plugin::MediaPortDirection::Out);
    assert_eq!(layout_out.kind_id.as_deref(), Some("2d.layout"));
    assert_eq!(layout_out.multiplicity, semio_framework::PortMultiplicity::Many);
    let all_ports = io.all_ports().await;
    assert!(all_ports.iter().any(|port| port.id == "artifact:in"));
    assert!(all_ports.iter().any(|port| port.id == "artifact:out"));
}
//#endregion 🔖️MediaPorts

#[test]
fn canvas_catalogue_actions_consume_the_neutral_renderer_envelope() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/🛍️canvas-catalogue/🔣️.json" )).expect("neutral catalogue actions");
    for case in fixture["cases"].as_array().unwrap() {
        let args: semio_framework_value::DslValue = case["args"].clone().into();
        let result = LayoutPlayApp::command_from_action(case["action"].as_str().unwrap(), &mut Some((args).clone()), &mut None);
        let Some(kind) = case["kind"].as_str() else {
            assert!(result.is_err(), "{} must refuse malformed or ambiguous catalogue input", case["id"]);
            continue;
        };
        let command = result.unwrap_or_else(|fault| panic!("{}: {}", case["id"], fault.message));
        let (actual, x, y, width, height) = match command {
            LayoutCommand::CanvasDragOver(payload) => (payload.kind, payload.x, payload.y, payload.width, payload.height),
            LayoutCommand::CanvasDrop(payload) => (payload.kind, payload.x, payload.y, payload.width, payload.height),
            _ => panic!("catalogue action routed to another command"),
        };
        assert_eq!(actual, kind, "{}", case["id"]);
        assert_eq!([x,y,width,height], [24.0,36.0,100.0,100.0]);
    }
}

#[semio_framework_async_macros::async_test]
async fn canvas_catalogue_retained_actions_preview_and_create_in_the_addressed_window() {
    use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::LayoutBlueprintWindowConfigOwner;
    use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::transient::LayoutBlueprintWindowTransientOwner;
    use semio_plugin::{ActionMeta, ViewModel, ViewWindowInstance, WindowConfigOwner};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/🛍️canvas-catalogue/🔣️.json")).unwrap();
    let view = ViewModel {
        window_instances: ["catalogue-left", "catalogue-right"].map(|id| ViewWindowInstance { id: id.into(), window_kind_id: LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID.into() }).into(),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let left = view.for_window_instance("catalogue-left").unwrap();
    let right = view.for_window_instance("catalogue-right").unwrap();
    for kind in ["page", "rect", "text", "image"] {
        let mut app = Box::new(layout_app_with_registry().await);
        let meta = ActionMeta { instance_id: 91, view_state: Some(std::sync::Arc::new(left.clone())), ..artifact_app_laws::meta("catalogue") };
        app.bind_instance_id(meta.instance_id).await;
        let outcome: Result<(), String> = async {
            let before = app.snapshot().map_err(|error| format!("{error:?}"))?;
            for action in ["canvasDragOver", "canvasDrop"] {
                let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["action"] == action && case["kind"] == kind).unwrap();
                let args: DslValue = case["args"].clone().into();
                let command = LayoutPlayApp::command_from_action(action, &mut Some((args).clone()), &mut None).map_err(|error| error.message)?;
                semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
                artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
                let transient = app.window_transient_snapshot(&left).map_err(|error| format!("{error:?}"))?.ok_or("addressed transient missing")?;
                let preview = &transient.get::<LayoutBlueprintWindowTransientOwner>().ok_or("blueprint transient missing")?.drop_preview;
                if action == "canvasDragOver" {
                    if preview.kind != kind || (preview.x, preview.y) != (-26.0, -14.0) { return Err(format!("preview mismatch: {preview:?}")); }
                    if app.snapshot().map_err(|error| format!("{error:?}"))? != before { return Err("preview changed document".into()); }
                } else if !preview.kind.is_empty() {
                    return Err("drop did not clear preview".into());
                }
                if let Some(other) = app.window_transient_snapshot(&right).map_err(|error| format!("{error:?}"))? {
                    if other.get::<LayoutBlueprintWindowTransientOwner>().is_some_and(|state| !state.drop_preview.kind.is_empty()) { return Err("preview crossed window identity".into()); }
                }
            }
            let after = app.snapshot().map_err(|error| format!("{error:?}"))?;
            if kind == "page" {
                if after.pages.len() != before.pages.len() + 1 { return Err("page drop did not create exactly one page".into()); }
            } else {
                if after.pages[0].frames.len() != before.pages[0].frames.len() + 1 { return Err("frame drop did not create exactly one frame".into()); }
                let frame = after.pages[0].frames.last().ok_or("created frame missing")?;
                if frame.kind_str() != kind || (frame.bounds().x, frame.bounds().y) != (-26.0, -14.0) { return Err(format!("created frame mismatch: {frame:?}")); }
            }
            Ok(())
        }.await;
        app.close_fixture();
        outcome.unwrap_or_else(|error| panic!("{kind}: {error}"));
    }
}

#[semio_framework_async_macros::async_test]
async fn dropping_a_catalogue_link_reuses_the_durable_source_and_proxy() {
    use semio_s_artifact_layout_layout_model::{Frame, LayoutCamera, io::text::snapshot::{parse_dsl, print_dsl}};
    use serde_json::{Value, json};

    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/🛍️canvas-catalogue/linked-asset.json")).unwrap();
    let command = |geometry: &Value, drag_data: String| {
        let mut args = geometry.clone();
        args["dragData"] = json!(drag_data);
        LayoutPlayApp::command_from_action("canvasDrop", &mut Some(args.into()), &mut None)
    };
    for refused in fixture["refusals"].as_array().unwrap() {
        assert!(command(&fixture["drop"], refused.to_string()).is_err());
    }
    let example = LayoutPlayApp::examples().into_iter().find(|example| example.id() == "linked-asset").unwrap();
    let example = parse_dsl(&example.document()).unwrap();
    assert_eq!(example.links[0].proxy_data_url.as_deref(), fixture["source"]["proxyDataUrl"].as_str());
    assert_eq!(example.links[0].id, fixture["expected"]["drag"]["sourceLinkId"].as_str().unwrap());

    let mut app = Box::new(layout_app_with_registry().await);
    dispatch(&mut app, command(&fixture["drop"], fixture["source"].to_string()).unwrap()).await;
    let before = app.snapshot().unwrap();
    let source = before.links.last().unwrap();
    assert_eq!(source.artifact_ref, fixture["source"]["artifactRef"].as_str().unwrap());
    assert_eq!(source.artifact_kind, fixture["expected"]["artifactKind"].as_str().unwrap());
    assert_eq!(source.proxy_data_url.as_deref(), fixture["source"]["proxyDataUrl"].as_str());

    let catalogue = render(&mut app, LAYOUT_PLAY_BODY_CATALOGUE).await;
    let raw = json!({ "kind": fixture["expected"]["kind"], "sourceDocumentId": app.stores.store.envelope().id, "sourceLinkId": source.id }).to_string();
    assert!(catalogue.contains(&format!("layout-catalogue.link.{}", source.id)));
    assert!(catalogue.contains(&json!(raw).to_string()), "{catalogue}");
    assert!(!catalogue.contains(source.proxy_data_url.as_deref().unwrap()));

    let camera = LayoutCamera { x: fixture["camera"]["x"].as_f64().unwrap(), y: fixture["camera"]["y"].as_f64().unwrap(), zoom: fixture["camera"]["zoom"].as_f64().unwrap() };
    dispatch(&mut app, LayoutCommand::SetCamera(semio_s_artifact_layout_layout_editor_commands::set_camera::SetCamera {
        surface_id: Some(LAYOUT_PLAY_SURFACE_BLUEPRINT.into()),
        camera,
    })).await;
    dispatch(&mut app, command(&fixture["drop"], raw).unwrap()).await;
    let after = parse_dsl(&print_dsl(&app.snapshot().unwrap())).unwrap();
    assert_eq!(after.links, before.links);
    assert_eq!(after.pages[0].frames.len(), before.pages[0].frames.len() + 1);
    let Frame::Image { link_id, bounds, .. } = after.pages[0].frames.last().unwrap() else { panic!("image frame") };
    assert_eq!(link_id, &source.id);
    assert_eq!(json!(bounds), fixture["expected"]["bounds"]);
    use semio_s_artifact_layout_layout_editor_commands::{
        LayoutInteractionSnapshot, canvas::canvas_layers,
        modes::edit::windows::blueprint::{config::LayoutWindowConfig, transient::LayoutWindowTransient},
    };
    let layers: Value = serde_json::from_str(&canvas_layers(
        &after, &semio_s_artifact_layout_layout_editor_commands::config::LayoutConfig::default(), &LayoutWindowConfig::default().canvas(), Some(&LayoutWindowTransient::default()), &LayoutInteractionSnapshot::default(), semio_s_artifact_layout_layout_editor_commands::modes::edit::tools::select::TOOL_ID,
    )).unwrap();
    let id = format!("{}.image", after.pages[0].frames.last().unwrap().id());
    let layer = layers.as_array().unwrap().iter().find(|layer| layer["id"].as_str() == Some(id.as_str())).unwrap();
    assert_eq!(layer["kind"], "image");
    assert_eq!(layer["dataUrl"].as_str(), source.proxy_data_url.as_deref());
    app.close_fixture();
}

//#region 🔤️PackageFonts
mod package_fonts {
    use semio_s_artifact_layout_layout_editor::LayoutPlayApp;
    use semio_s_artifact_layout_layout_engine::scene::{layout_engine_and_views::LayoutEngine, text_fonts::text_font_asset_declarations};
    use semio_plugin::reactor::{admit_package_assets_for_testing, package_asset};

    fn catalog() -> std::path::PathBuf {
        let relative = std::path::Path::new(semio_s_artifact_layout_layout_engine::scene::text_fonts::TEXT_FONT_ASSET_ROOT);
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find_map(|ancestor| ancestor.join(relative).is_dir().then(|| ancestor.to_path_buf())).expect("the repository root sits above the editor package")
    }

    #[test]
    fn the_plugin_declares_assets_whose_bytes_the_open_event_delivers_to_the_app_and_the_engine_shapes_with_them() {
        let root = catalog();
        let delivered: Vec<(String, Vec<u8>)> = text_font_asset_declarations().into_iter().map(|declaration| (declaration.name.clone(), std::fs::read(root.join(&declaration.name)).expect("declared font file"))).collect();
        assert_eq!(delivered.len(), 15);
        admit_package_assets_for_testing(delivered);
        assert!(text_font_asset_declarations().iter().all(|declaration| package_asset(&declaration.name).is_some_and(|bytes| bytes.len() as u64 == declaration.size_bytes)), "every declared font must read back through the SDK accessor");
        let _app = LayoutPlayApp::default();
        let mut engine = LayoutEngine::new();
        let shaped = engine.layout_story(&semio_s_artifact_layout_layout_model::TextStory { id: "story".into(), content: "Hello".into(), style_runs: Vec::new() }, &semio_s_artifact_layout_layout_model::ParagraphStyle { id: "p".into(), name: "p".into(), font_family: "Layout Sans".into(), font_size: 12.0, font_weight: 400, leading: 14.4, tracking: 0.0, alignment: "left".into(), ..Default::default() }, 200.0, 100.0);
        assert_eq!(shaped.0.glyphs.len(), 5);
        assert!(shaped.0.glyphs.iter().all(|glyph| glyph.glyph_id != 0), "the layout font and the delivered built-in families shape real glyphs");
    }
}
//#endregion 🔤️PackageFonts

#[test]
fn interchange_shell_actions_decode_the_selected_page_and_document_payloads(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🚪️io/🔀️interchange/🧪️fixtures/🔣️.json")).unwrap();let case=fixture["cases"].as_array().unwrap().iter().find(|case|case["id"]=="interchange-shell-controls").unwrap();
    for action in case["actions"].as_array().unwrap(){let id=action["id"].as_str().unwrap();let command=LayoutPlayApp::command_from_action(id,&mut Some(semio_framework_pack_json::from_json_str::<DslValue>(&action["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),&mut None).unwrap();assert_eq!(command.command_id(),id);match command{LayoutCommand::ExportStep(payload)=>assert_eq!(payload.page_id.as_deref(),Some("selected-page")),LayoutCommand::ExportIdml(_)=>{},_=>panic!("interchange export command")}}
}

#[semio_framework_async_macros::async_test]
async fn nested_preflight_action_selects_and_switches_its_addressed_window_page() {
    use semio_plugin::ArtifactEditor;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🔀️args-bridge/🧪️fixture.json")).unwrap();
    let case = &fixture["cases"][0];
    let mut args = Some(semio_framework_pack_json::from_json_str::<DslValue>(&case["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let command = LayoutPlayApp::command_from_action("focusPreflightIssue", &mut args, &mut None).unwrap();
    let mut app = layout_app().await;
    dispatch(&mut app, command).await;
    let selection = app.interaction_state().await;
    assert_eq!(selection.selection.get(semio_s_artifact_layout_layout_editor_commands::LAYOUT_INTERACTION_ELEMENTS).unwrap().ids, vec![case["expected"]["objectId"].as_str().unwrap().to_string()]);
    let object_id = case["expected"]["objectId"].as_str().unwrap();
    let owner = app.snapshot().unwrap().pages.iter().find(|page| page.frames.iter().any(|frame| frame.id() == object_id)).map(|page| page.id.clone()).unwrap();
    async fn summary(app: &mut LayoutApp) -> String {
        let view = context::windowed_view().for_window_instance(context::WINDOW).unwrap();
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, LAYOUT_PLAY_BODY_INSPECTION, &view, app.1.cx()).await.unwrap()
    }
    let projection = summary(&mut app).await;
    assert!(projection.contains(&format!("\"description\":\"{owner}\"")), "the focused frame's own page must be the addressed window inspector summary: {projection}");
    let page_id = case["expected"]["pageId"].as_str().unwrap();
    assert_ne!(owner, page_id, "the fixture's named page must differ from the frame's own page to prove the frame's page wins");
    dispatch(&mut app, LayoutCommand::FocusPreflightIssue(FocusPreflightIssue { object_id: None, page_id: Some(page_id.into()) })).await;
    let projection = summary(&mut app).await;
    assert!(projection.contains(&format!("\"description\":\"{page_id}\"")), "a page-only issue must switch the addressed window to that page: {projection}");
}

#[test]
fn read_only_context_keeps_actual_media_identity_and_denies_entity_authoring() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🧪️tests/🧫️fixtures/🪪️entity-id/🔣️.json")).unwrap();
    for row in fixture["readOnly"].as_array().unwrap() {
        let operation=semio_plugin::__job::Operation::new(semio_plugin::__job::OperationId(row["operationId"].as_u64().unwrap()),semio_plugin::__job::RevisionId(17),semio_plugin::__job::Generation(row["generation"].as_u64().unwrap()),19);
        let retained=semio_framework_value::RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:71,maximum_capacity_bytes:83,maximum_release_bytes:97,maximum_depth:5};
        let context=semio_plugin::AppOperationContext::for_read_only(row["appInstanceId"].as_u64().unwrap()as u32,row["documentId"].as_str().unwrap().into(),operation,[row["canonicalRevisionByte"].as_u64().unwrap()as u8;32],retained);
        assert_eq!(context.app_instance_id,row["appInstanceId"].as_u64().unwrap()as u32);
        assert_eq!(context.parent_document_id,row["documentId"].as_str().unwrap());
        assert_eq!((context.operation_id,context.generation),(operation.operation.0,operation.generation.0));
        assert_eq!(context.canonical_base_revision,[row["canonicalRevisionByte"].as_u64().unwrap()as u8;32]);
        assert_eq!(context.retained,retained);
        assert_eq!(context.entity_id("frame","created").is_ok(),row["authoringAccepted"].as_bool().unwrap());
    }
}

#[semio_framework_async_macros::async_test]
async fn original_media_export_handoff_preserves_snapshot_and_closes_completed_or_cancelled_custody() {
    use semio_plugin::artifact_app_laws::{submit_fixture_media_export,poll_fixture_media_export};
    use semio_plugin::ArtifactMediaExportPoll;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎥️media-export-job-and-factories/🧪️fixture.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap(){
        let mut app=layout_app().await;
        let before=app.snapshot().expect("original projection");
        let handle=submit_fixture_media_export(&mut app.0,fixture["port"].as_str().unwrap(),app.1.cx()).await.expect("real media request admission");
        let cancelled=row["cancel"].as_bool().unwrap();
        if cancelled{
            app.0.cancel_media_export(&handle).await.expect("cancel actual media handle");
            assert!(poll_fixture_media_export(&mut app.0,&handle,app.1.cx()).await.is_err(),"a cancelled handle transfers to the bounded close lane");
            println!("[media-handoff] {}",serde_json::json!({"name":row["name"],"cancelled":true,"unchanged":app.snapshot().unwrap()==before}));
            assert_eq!(app.snapshot().unwrap(),before);app.close_fixture();continue
        }
        let mut terminal=false;
        for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns(){
            semio_framework_async::yield_once().await;
            match poll_fixture_media_export(&mut app.0,&handle,app.1.cx()).await.expect("actual media poll"){
                ArtifactMediaExportPoll::Running{..}=>{},
                ArtifactMediaExportPoll::Cancelled=>panic!("a live uncancelled export cannot answer cancelled"),
                ArtifactMediaExportPoll::Complete(result)=>{assert_eq!(result.schema,fixture["schema"].as_str().unwrap());assert_eq!(result.mime_type,fixture["mime"].as_str().unwrap());let schema=result.schema.clone();let json=retained_media_json(&mut app.0,&handle,result,app.1.cx()).await;let projection:serde_json::Value=serde_json::from_str(&json).expect("actual vector projection JSON");assert_eq!(projection["schema"],fixture["projectionSchema"]);assert_eq!(projection["source"]["documentId"],handle.parent_document_id);let revision=projection["source"]["frontierRevision"].as_str().unwrap();assert_eq!(revision.len(),64);assert!(revision.bytes().all(|byte|byte.is_ascii_hexdigit()&&!byte.is_ascii_uppercase()));assert!(projection["svg"].as_str().unwrap().contains("<svg"));println!("[media-handoff] {}",serde_json::json!({"name":row["name"],"schema":schema,"mime":fixture["mime"],"text":json,"cancelled":false,"unchanged":app.snapshot().unwrap()==before}));terminal=true;break},
                ArtifactMediaExportPoll::Failed(reason)=>panic!("original media export refused: {reason}"),
            }
        }
        assert!(terminal,"actual submitted media must terminate");
        assert_eq!(app.snapshot().unwrap(),before);
        app.close_fixture();
    }
}

use semio_s_artifact_layout_layout_host::LayoutDrawingMembers;

async fn retained_media_json<P:semio_plugin::PluginApp>(app:&mut P,handle:&semio_plugin::ArtifactMediaExportHandle,result:semio_plugin::ArtifactMediaExportResult,cx:&mut semio_plugin::__job::StepContext<'_>)->String{
    use semio_plugin::artifact_app_laws::{retain_fixture_media_export_result,take_fixture_media_export_chunk};
    let status=retain_fixture_media_export_result(app,handle,result,cx).await.expect("retain exact media output");
    let mut output=Vec::new();let mut terminal=false;
    while !terminal{if let Some(chunk)=take_fixture_media_export_chunk(app,handle,&mut terminal,cx).await.expect("take exact media output page"){output.extend(chunk)}}
    assert_eq!(output.len() as u64,status.total_bytes);
    String::from_utf8(output).expect("actual vector projection JSON")
}

#[semio_framework_async_macros::async_test]
async fn original_media_projection_reads_the_genuinely_registered_drawing_child() {
    use semio_plugin::{App,EditorApp};
    use semio_plugin::artifact_app_laws::{new_app_with_registry_and_members,OriginalFixtureScope,submit_fixture_media_export,poll_fixture_media_export,close_registered_fixture_app};
    use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
    use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
    fn manifest()->App{App{definition:create_layout_app(),examples:Vec::new()}}
    for cancel_after_output in [false,true]{
    let policy=semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut identity=artifact_app_laws::fixture_identity();
    let mut app=new_app_with_registry_and_members::<EditorApp<LayoutPlayApp>,LayoutDrawingMembers>(manifest,protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()),policy,&mut identity).await;
    app.bind_instance_id(context::INSTANCE).await;
    let mut caller=OriginalFixtureScope::admit();
    let media_laws:serde_json::Value=serde_json::from_str(include_str!("../../🎥️media-export-job-and-factories/🧪️fixture.json")).unwrap();let child_law=&media_laws["mountedChild"];
    let transport:serde_json::Value=serde_json::from_str(include_str!("../../../🧬️schema/🧬️mutations/🖊️set-page-background-drawing/🧪️tests/🔣️transport.json")).unwrap();
    let mut document=app.snapshot().unwrap();document.pages[0].frames.clear();for layer in &mut document.pages[0].layers{layer.object_ids.clear()}
    document.pages[0].background_drawing=Some(semio_framework_pack_json::from_json_str(&transport["cases"][0]["input"]["SetPageBackgroundDrawing"]["drawing"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let member=document.pages[0].background_drawing.as_ref().unwrap();let child_id=member.handle.child_id.clone();let dialect=member.handle.target.dialect.clone();
    app.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply{mutations:vec![semio_s_artifact_layout_layout_mutations::LayoutMutation::ReplaceDocument(semio_s_artifact_layout_layout_mutations_content::replace_document::ReplaceDocument{document})],transaction:None},&mut identity).await.expect("real parent declares its Drawing member");
    let corpus:serde_json::Value=serde_json::from_str(include_str!("../../⚙️engine/🎬️scene/🧵️drawing/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let drawing:DrawingSnapshot=semio_framework_pack_json::from_json_str(&corpus["cases"][child_law["sourceCase"].as_u64().unwrap()as usize]["content"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut envelope=store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,DrawingMutation>("drawing.document",&child_id,drawing,None,&store::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);envelope.dialect=Some(dialect.clone());envelope.owner=Some(store::OwnerRef{parent:semio_framework_artifact_reference::ArtifactRef{artifact_id:app.stores.store.envelope().id.clone(),dialect:app.stores.store.envelope().dialect.clone().expect("actual parent dialect")},slot:child_law["slot"].as_str().unwrap().to_string(),child_id:child_id.clone()});
    let mut child=store::ArtifactStore::new::<store::os_store::ArtifactSnapshotPublication>(envelope,protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
    store::install_funded_member_store_owners(&mut child,&semio_s_artifact_draw_drawing_editor_store_preparation::DrawingMemberStoreProducer).expect("actual Drawing owner catalog");
    assert_eq!(child_id,child_law["childId"].as_str().unwrap());app.register_child(child_law["slot"].as_str().unwrap().to_string(),child_id.clone(),dialect,LayoutDrawingMembers::Drawing(Box::new(child)),&mut identity).await.unwrap_or_else(|_|panic!("real parent reference admits its actual child"));
    let before=app.snapshot().unwrap();
    let handle=submit_fixture_media_export(&mut app,"layout:out",caller.cx()).await.unwrap();let mut complete=false;let mut cancellation_bytes=None;
    for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns(){semio_framework_async::yield_once().await;semio_framework_job::testkit::issue_initiating_event(caller.cx(),artifact_app_laws::OriginalFixtureCaller::event_stock()).expect("the initiating event stock is issued");match poll_fixture_media_export(&mut app,&handle,caller.cx()).await.unwrap(){semio_plugin::ArtifactMediaExportPoll::Running{..}=>{if cancel_after_output&&cancellation_bytes.is_none(){let bytes=app.media.media_exports.get(handle.operation_id.0).map_or(0,|active|active.output_credit.bytes());if bytes>=child_law["cancelAfterOutputBytes"].as_u64().unwrap()as usize{cancellation_bytes=Some(bytes);app.cancel_media_export(&handle).await.unwrap();assert!(poll_fixture_media_export(&mut app,&handle,caller.cx()).await.is_err(),"a cancelled handle transfers to the bounded close lane");let bytes=cancellation_bytes.expect("cancel only after actual child export output was credited");println!("[media-child-cancel] {}",serde_json::json!({"childId":child_id,"creditedBytes":bytes,"cancelled":true,"unchanged":app.snapshot().unwrap()==before}));complete=true;break}}},semio_plugin::ArtifactMediaExportPoll::Cancelled=>panic!("a live uncancelled export cannot answer cancelled"),semio_plugin::ArtifactMediaExportPoll::Complete(result)=>{assert!(!cancel_after_output,"cancellation cut must occur after actual child source use and before completion");let json=retained_media_json(&mut app,&handle,result,caller.cx()).await;let value:serde_json::Value=serde_json::from_str(&json).unwrap();assert_eq!(value["source"]["documentId"],handle.parent_document_id);assert!(value["svg"].as_str().unwrap().contains(child_law["expectedSvgCommand"].as_str().unwrap()),"genuine child quadratic marker must survive composition");println!("[media-child] {}",serde_json::json!({"childId":child_id,"documentId":handle.parent_document_id,"projection":value,"unchanged":app.snapshot().unwrap()==before}));complete=true;break},other=>panic!("actual Drawing media unexpectedly terminated: {other:?}")}}
    assert!(complete);assert_eq!(app.snapshot().unwrap(),before);
    close_registered_fixture_app(&mut app,policy,caller.cx()).unwrap();caller.retire();
    }
}

#[semio_framework_async_macros::async_test]
async fn page_measure_is_scoped_to_the_addressed_canvas_window() {
    let law:serde_json::Value=serde_json::from_str(include_str!("page-measure.json")).unwrap();
    let mut app=layout_app().await;
    for (window_id,kind) in [("test-blueprint",LAYOUT_PLAY_WINDOW_BLUEPRINT),("test-preview",LAYOUT_PLAY_WINDOW_PREVIEW),("test-other","other")] {
        let view=semio_plugin::ViewModel {
            window_id:Some(window_id.into()),
            window_instances:vec![semio_plugin::ViewWindowInstance{id:window_id.into(),window_kind_id:kind.into()}],
            ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native)
        };
        let rows=app.window_measures(&view).await;
        if kind=="other" {assert!(rows.is_empty());continue;}
        let measures=rows.get(window_id).expect("addressed window measures");
        assert_eq!(measures.len(),if kind==LAYOUT_PLAY_WINDOW_BLUEPRINT{2}else{1});
        if kind==LAYOUT_PLAY_WINDOW_BLUEPRINT{assert!(matches!(&measures[1],semio_plugin::WindowMeasure::Group{..}));}
        match &measures[0] {
            semio_plugin::WindowMeasure::Select{label,value,items,on_change,..}=>{
                assert_eq!(label.as_deref(),law["labels"]["en"].as_str());
                assert_eq!(on_change.action,law["action"].as_str().unwrap());
                assert_eq!(value, &app.snapshot().unwrap().pages[0].id);
                assert_eq!(items.len(),app.snapshot().unwrap().pages.len());
            },
            _=>panic!("expected a page select"),
        }
    }
}

/// 🌐️ The language-agnostic host corpus (`host-gumball-gestures.json`): every gumball gesture exactly as the canvas overlay dispatches
/// it (camelCase host args with the unused `dz`/`ax`/`ay`/`az`/`sz` axes and the host's `surfaceId`) must decode through the real args
/// bridge, stream into the window's one open transaction without touching the document, and the commit moves it (the one-row law is `transform-tool-transactions`).
#[semio_framework_async_macros::async_test]
async fn host_gumball_gestures_move_the_document_in_one_row_each() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("host-gumball-gestures.json")).expect("corpus");
    let origin = |app: &context::LayoutApp| { let bounds = app.0.snapshot().expect("projection").pages[0].frames.iter().find(|frame| frame.id() == "frame-1").expect("frame-1").bounds().clone(); (bounds.x, bounds.y) };
    let command = |step: &serde_json::Value| {
        let mut args = step["args"].clone();
        args["surfaceId"] = serde_json::Value::from("layout.play.blueprint");
        LayoutPlayApp::command_from_action(step["action"].as_str().expect("action"), &mut Some(DslValue::from(&args)), &mut None).unwrap_or_else(|error| panic!("{} failed to bridge: {}", step["action"], error.message))
    };
    for case in corpus["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let mut app = layout_app_with_registry().await;
        dispatch(&mut app, LayoutCommand::SetWindowOption(semio_s_artifact_layout_layout_editor_commands::set_window_option::SetWindowOption { surface_id: None, option: semio_s_artifact_layout_layout_editor_commands::set_window_option::SNAPPING.into(), enabled: false })).await;
        let (before, head) = (origin(&app), app.0.snapshot().expect("head"));
        for tick in case["ticks"].as_array().expect("ticks") {
            dispatch(&mut app, command(tick)).await;
            assert_eq!(origin(&app), before, "{name}: a stream tick never moves the document");
        }
        dispatch(&mut app, command(&case["commit"])).await;
        assert_ne!(app.0.snapshot().expect("moved head"), head, "{name}: the document changed");
        if let Some(moved) = case["moved"].as_array() {
            assert_eq!(origin(&app), (before.0 + moved[0].as_f64().expect("x"), before.1 + moved[1].as_f64().expect("y")), "{name}: the document moved");
        }
        app.close_fixture();
    }
}

/// 🫧️ A card field scrubbed as one press: the handler keeps deciding over the committed document, so ticks are never history, the release is one undo step even when it repeats the last tick, and a release back at the start leaves no trace.
#[semio_framework_async_macros::async_test]
async fn a_card_field_scrub_holds_the_document_until_release_and_undoes_in_one_step() {
    use semio_plugin::artifact_app_laws::{dispatch_fixture_command, fixture_identity, settle_framework_reserved_admission, settle_registered_typed_operation};
    use semio_s_artifact_layout_layout_editor::unit_tests::context::{window_meta, LayoutApp, INSTANCE, WINDOW};
    use semio_s_artifact_layout_layout_model::Frame;
    async fn command(app: &mut LayoutApp, action: &str, args: Option<serde_json::Value>) {
        let args = args.map(|value| DslValue::from(&value));
        let plugin_id = if matches!(action, "undo" | "redo") { "framework" } else { "" };
        let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: plugin_id.into(), app_id: semio_s_artifact_layout_layout_editor_commands::LAYOUT_PLAY_APP_ID.into() }, command_id: action.into() };
        let admitted = dispatch_fixture_command(&mut app.0, &address, args, Some("edit"), &window_meta(WINDOW), &mut fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{action} is admitted: {fault:?}"));
        settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("reserved work settles");
        settle_registered_typed_operation(&mut app.0, INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx()).await.expect("settles");
    }
    fn cards(app: &LayoutApp) -> Vec<(String, String)> {
        app.0.snapshot().expect("projection").pages[0].frames.iter().filter_map(|frame| match frame {
            Frame::Card { id, content, .. } => Some((id.clone(), content.clone())),
            _ => None,
        }).collect()
    }
    let mut app = layout_app_with_registry().await;
    let page = app.0.snapshot().expect("projection").pages[0].id.clone();
    command(&mut app, "addFrame", Some(serde_json::json!({ "kind": "card-shape", "pageId": page }))).await;
    let frame = cards(&app).pop().expect("card").0;
    let content = |app: &LayoutApp| cards(app).into_iter().find(|(id, _)| *id == frame).expect("card").1;
    let placed = content(&app);
    let patch = |value: u32, gesture: &str, commit: bool| serde_json::json!({ "pageId": page, "frameId": frame, "field": "card.corners", "value": value, "gesture": gesture, "commit": commit });
    for value in [6, 7] {
        command(&mut app, "patchFrame", Some(patch(value, "corners:1", false))).await;
        assert_eq!(content(&app), placed, "a tick is never history");
    }
    command(&mut app, "patchFrame", Some(patch(7, "corners:1", true))).await;
    let released = content(&app);
    assert!(released.contains("\"corners\":7"), "{released}");
    command(&mut app, "undo", None).await;
    assert_eq!(content(&app), placed, "one undo takes the whole press back");
    command(&mut app, "redo", None).await;
    assert_eq!(content(&app), released);
    command(&mut app, "patchFrame", Some(patch(9, "corners:2", false))).await;
    command(&mut app, "patchFrame", Some(patch(7, "corners:2", true))).await;
    assert_eq!(content(&app), released, "a release back at the start changes nothing");
    command(&mut app, "undo", None).await;
    assert_eq!(content(&app), placed, "and adds no undo step");
    app.close_fixture();
}

/// 🃏️ The linked-asset example carries one card of every registered kind, each with valid content and, where the kind reads a file, a link to one it reads.
#[test]
fn the_linked_asset_example_shows_every_registered_card() {
    use semio_s_artifact_layout_layout_editor_commands::cards;
    use semio_s_artifact_layout_layout_model::{io::text::snapshot::parse_dsl, Frame};
    let example = LayoutPlayApp::examples().into_iter().find(|example| example.id() == "linked-asset").expect("example");
    let document = parse_dsl(&example.document()).expect("parses");
    let mut kinds = Vec::new();
    for frame in document.pages.iter().flat_map(|page| &page.frames) {
        let Frame::Card { card_kind, content, link_id, .. } = frame else { continue };
        let card = cards::entry(card_kind).expect("registered kind");
        assert!(serde_json::from_str::<serde_json::Value>(content).is_ok_and(|value| value.is_object()), "{card_kind}");
        if !card.descriptor.media.is_empty() {
            let link = document.links.iter().find(|link| Some(&link.id) == link_id.as_ref()).expect("linked file");
            let data_url = link.proxy_data_url.as_deref().expect("data url");
            assert!(card.descriptor.media.iter().any(|media| data_url.starts_with(&format!("data:{};base64,", media.mime))), "{card_kind}");
        }
        kinds.push(card_kind.clone());
    }
    assert_eq!(kinds, cards::entries().iter().map(|card| card.descriptor.kind).collect::<Vec<_>>());
}
