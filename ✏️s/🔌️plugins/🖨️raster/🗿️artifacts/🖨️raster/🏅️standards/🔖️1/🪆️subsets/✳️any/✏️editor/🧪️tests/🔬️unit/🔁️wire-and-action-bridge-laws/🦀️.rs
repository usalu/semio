/// 🔁️ Command wire, retained route and host action bridge laws.

#[test]
fn bridged_window_actions_capture_the_declared_origin_or_target() {
    use semio_plugin::{ArtifactEditor, ViewModel, ViewWindowInstance};
    let rows: serde_json::Value = serde_json::from_str(include_str!("window-authority.json")).unwrap();
    let view = ViewModel { window_instances: [("left", "raster-composite"), ("right", "raster-composite"), ("navigator", "raster-navigator")].into_iter().map(|(id, kind)| ViewWindowInstance { id: id.into(), window_kind_id: kind.into() }).collect(), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    for row in rows.as_array().unwrap() {
        let action = row["action"].as_str().unwrap();
        let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&row["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        let command = <RasterPlayApp as ArtifactEditor>::command_from_action(action, &mut Some(args), &mut None).unwrap();
        let mut origin = view.for_window_instance(row["origin"].as_str().unwrap()).unwrap();
        origin.focused_window_id = Some("right".into());
        let target = <RasterPlayApp as ArtifactEditor>::retained_typed_window_config_target(action, &command, Some(&origin));
        if row["target"].is_null() { assert!(target.is_err(), "{action}"); }
        else { assert_eq!(target.unwrap(), Some((row["target"].as_str().unwrap(), row["kind"].as_str().unwrap())), "{action}"); }
    }
}

/// 🎛️ Non-default controls, so every field travels the wire.
fn transform_controls() -> semio_s_artifact_raster_raster_editor::commands::geometry_controls::RasterTransformControls {
    semio_s_artifact_raster_raster_editor::commands::geometry_controls::RasterTransformControls { pivot_x: 1.0, pivot_y: 2.0, translate_x: 3.0, translate_y: -4.0, scale_x: 1.5, scale_y: 0.5, rotation_degrees: 30.0, skew_x_degrees: 5.0, skew_y_degrees: -5.0, flip_horizontal: true, flip_vertical: false, constrain_proportions: false }
}

/// 🧾️ One representative value per row, in declaration (= binary ordinal) order — TEMPLATE.md §7's
/// permanent wire guard, feeding the round-trip/keyword-uniqueness/leading-token laws below.
fn every_command() -> Vec<RasterCommand> {
    vec![
        RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() }),
        RasterCommand::DropLayerKind(semio_s_artifact_raster_raster_editor::commands::drop_layer_kind::DropLayerKind { kind: "group".into() }),
        RasterCommand::SetLayerVisible(semio_s_artifact_raster_raster_editor::commands::set_layer_visible::SetLayerVisible { layer_id: "l1".into(), visible: Some(true) }),
        RasterCommand::ToggleLayerVisible(semio_s_artifact_raster_raster_editor::commands::toggle_layer_visible::ToggleLayerVisible { layer_id: "l1".into() }),
        RasterCommand::DeleteLayer(semio_s_artifact_raster_raster_editor::commands::delete_layer::DeleteLayer { layer_id: "l1".into() }),
        RasterCommand::DuplicateLayer(semio_s_artifact_raster_raster_editor::commands::duplicate_layer::DuplicateLayer { layer_id: "l1".into() }),
        RasterCommand::PatchLayer(semio_s_artifact_raster_raster_editor::commands::patch_layer::PatchLayer { layer_id: "l1".into(), field: "opacity".into(), value: "0.4".into() }),
        RasterCommand::PatchLayers(semio_s_artifact_raster_raster_editor::commands::patch_layers::PatchLayers { layer_ids: vec!["a".into(), "b".into()], field: "name".into(), value: "Renamed".into() }),
        RasterCommand::MoveLayer(semio_s_artifact_raster_raster_editor::commands::move_layer::MoveLayer { layer_id: "l1".into(), target_row_id: "raster-play-layers".into(), drop_position: "after".into() }),
        RasterCommand::SetBrushSize(semio_s_artifact_raster_raster_editor::commands::set_brush_size::SetBrushSize { value: 40.0 }),
        RasterCommand::SetBrushOpacity(semio_s_artifact_raster_raster_editor::commands::set_brush_opacity::SetBrushOpacity { value: 0.5 }),
        RasterCommand::SetBrushColor(semio_s_artifact_raster_raster_editor::commands::set_brush_color::SetBrushColor { value: "#e07020".into() }),
        RasterCommand::SetBrushHardness(semio_s_artifact_raster_raster_editor::commands::set_brush_hardness::SetBrushHardness { value: 0.25 }),
        RasterCommand::SetPaintTarget(semio_s_artifact_raster_raster_editor::commands::set_paint_target::SetPaintTarget{value:"mask".into()}),
        RasterCommand::SetMaskValue(semio_s_artifact_raster_raster_editor::commands::set_mask_value::SetMaskValue{value:96}),
        RasterCommand::SetCompositeViewport(semio_s_artifact_raster_raster_editor::commands::set_composite_viewport::SetCompositeViewport { width: 640.0, height: 480.0 }),
        RasterCommand::SetCamera(semio_s_artifact_raster_raster_editor::commands::camera::set_camera::SetCamera { camera: semio_s_artifact_raster_raster_model::RasterCamera { x: 1.0, y: 2.0, zoom: 1.5 } }),
        RasterCommand::SetCameraZoom(semio_s_artifact_raster_raster_editor::commands::camera::set_camera_zoom::SetCameraZoom { zoom: 2.0 }),
        RasterCommand::SetActiveExample(semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() }),
        RasterCommand::ExportPng(semio_s_artifact_raster_raster_editor::commands::export_png::ExportPng::default()),
        RasterCommand::FlattenLayers(semio_s_artifact_raster_raster_editor::commands::flatten_layers::FlattenLayers {name:Some("Flattened Image".into())}),
        RasterCommand::MergeDown(semio_s_artifact_raster_raster_editor::commands::merge_down::MergeDown {layer_id:"l1".into()}),
        RasterCommand::MaskFromSelection(semio_s_artifact_raster_raster_editor::commands::mask_from_selection::MaskFromSelection {layer_id:"l1".into(),expected_image_key:None}),
        RasterCommand::PaintStroke(semio_s_artifact_raster_raster_editor::commands::paint_stroke::PaintStroke { ps: None, layer_id: "l1".into(), tool: "eraser".into(), xs: vec![0.5, 3.25], ys: vec![1.5, 2.0], phase: None, reason: None, press: None }),
        RasterCommand::FillRegion(semio_s_artifact_raster_raster_editor::commands::fill_region::FillRegion { layer_id: "l1".into(), x: 1.5, y: 0.25, press: None }),
        RasterCommand::MagicErase(semio_s_artifact_raster_raster_editor::commands::magic_erase::MagicErase { layer_id: "l1".into(), x: 1.5, y: 0.25, press: None }),
        RasterCommand::ImportCube(semio_s_artifact_raster_raster_editor::commands::import_cube::ImportCube { layer_ids: vec!["grade".into()] }),
        RasterCommand::ImportCubeFile(semio_s_artifact_raster_raster_editor::commands::import_cube::file::ImportCubeFile { layer_ids: Vec::new(), payload: "LUT_3D_SIZE 2".into() }),
        RasterCommand::SetFillTolerance(semio_s_artifact_raster_raster_editor::commands::set_fill_tolerance::SetFillTolerance { value: 40 }),
        RasterCommand::ApplyFilter(semio_s_artifact_raster_raster_editor::commands::apply_filter::ApplyFilter { layer_id: "l1".into(), filter: "posterize".into(), params: semio_framework_value::DslValue::Object(vec![("levels".into(), semio_framework_value::DslValue::uint(4))]), press: None }),
        RasterCommand::TransformImage(semio_s_artifact_raster_raster_editor::commands::transform_image::TransformImage { layer_id: "l1".into(), operation: "crop".into(), x: 1, y: 2, width: 3, height: 4, bilinear: false, press: None }),
        RasterCommand::FillSelection(semio_s_artifact_raster_raster_editor::commands::fill_selection::FillSelection { layer_id: "l1".into(), press: None }),
        RasterCommand::SetFilterKind(semio_s_artifact_raster_raster_editor::commands::set_filter_kind::SetFilterKind { value: "gamma".into() }),
        RasterCommand::SetFilterParameter(semio_s_artifact_raster_raster_editor::commands::set_filter_parameter::SetFilterParameter { name: "amount".into(), value: semio_framework_value::DslValue::float(1.25) }),
        RasterCommand::SetImageGrid(semio_s_artifact_raster_raster_editor::commands::set_image_grid::SetImageGrid { field: "width".into(), value: "32".into() }),
        RasterCommand::SelectPixels(semio_s_artifact_raster_raster_editor::commands::select_pixels::SelectPixels {layer_id:"l1".into(),target:"pixels".into(),expected_image_key:None,width:8,height:8,method:"rectangle".into(),mode:"replace".into(),path:"[[0,0],[4,4]]".into()}),
        RasterCommand::ImportPng(semio_s_artifact_raster_raster_editor::commands::import_png::ImportPng {}),
        RasterCommand::ImportPngFile(semio_s_artifact_raster_raster_editor::commands::import_png::file::ImportPngFile { payload: "data:image/png;base64,iVBORw0KGgo=".into() }),
        RasterCommand::SetSelectionRadius(semio_s_artifact_raster_raster_editor::commands::set_selection_radius::SetSelectionRadius { value: 6 }),
        RasterCommand::SetSelectionMerge(semio_s_artifact_raster_raster_editor::commands::set_selection_merge::SetSelectionMerge { value: "add".into() }),
        RasterCommand::RecenterComposite(semio_s_artifact_raster_raster_editor::commands::recenter_composite::RecenterComposite { target_window_id: "raster-composite".into(), x: 1.0, y: 2.0 }),
        RasterCommand::DeleteSelection(semio_s_artifact_raster_raster_editor::commands::delete_selection::DeleteSelection {}),
        RasterCommand::DuplicateSelection(semio_s_artifact_raster_raster_editor::commands::duplicate_selection::DuplicateSelection {}),
        RasterCommand::SelectAllPixels(semio_s_artifact_raster_raster_editor::commands::select_all_pixels::SelectAllPixels {}),
        RasterCommand::DeselectPixels(semio_s_artifact_raster_raster_editor::commands::deselect_pixels::DeselectPixels {}),
        RasterCommand::InvertPixelSelection(semio_s_artifact_raster_raster_editor::commands::invert_pixel_selection::InvertPixelSelection {}),
        RasterCommand::IncreaseBrushSize(semio_s_artifact_raster_raster_editor::commands::increase_brush_size::IncreaseBrushSize {}),
        RasterCommand::DecreaseBrushSize(semio_s_artifact_raster_raster_editor::commands::decrease_brush_size::DecreaseBrushSize {}),
        RasterCommand::SwapColors(semio_s_artifact_raster_raster_editor::commands::swap_colors::SwapColors {}),
        RasterCommand::EditLayerStyle(semio_s_artifact_raster_raster_editor::commands::layer_style::edit_layer_style::EditLayerStyle { layer_id: "l1".into(), field: "outerGlow".into(), value: "true".into(), gesture: None }),
        RasterCommand::ToggleDropShadow(semio_s_artifact_raster_raster_editor::commands::layer_style::toggle_drop_shadow::ToggleDropShadow { layer_ids: vec!["l1".into()] }),
        RasterCommand::ToggleOutline(semio_s_artifact_raster_raster_editor::commands::layer_style::toggle_outline::ToggleOutline { layer_ids: vec!["l1".into(), "l2".into()] }),
        RasterCommand::CopyLayerStyle(semio_s_artifact_raster_raster_editor::commands::layer_style::copy_layer_style::CopyLayerStyle { layer_id: "l1".into() }),
        RasterCommand::PasteLayerStyle(semio_s_artifact_raster_raster_editor::commands::layer_style::paste_layer_style::PasteLayerStyle { layer_ids: vec!["l2".into()] }),
        RasterCommand::ClearLayerStyle(semio_s_artifact_raster_raster_editor::commands::layer_style::clear_layer_style::ClearLayerStyle { layer_ids: vec!["l2".into()] }),
        RasterCommand::SetSecondaryColor(semio_s_artifact_raster_raster_editor::commands::set_secondary_color::SetSecondaryColor { value: "#101010".into() }),
        RasterCommand::ExportJpeg(semio_s_artifact_raster_raster_editor::commands::export_jpeg::ExportJpeg { quality: Some(75), background: Some("#102030".into()), ..Default::default() }),
        RasterCommand::GroupLayers(semio_s_artifact_raster_raster_editor::commands::arrange_layers::group_layers::GroupLayers { layer_ids: vec!["a".into(), "b".into()], name: Some("Sky".into()) }),
        RasterCommand::UngroupLayers(semio_s_artifact_raster_raster_editor::commands::arrange_layers::ungroup_layers::UngroupLayers { layer_ids: vec!["a".into()] }),
        RasterCommand::RaiseLayers(semio_s_artifact_raster_raster_editor::commands::arrange_layers::raise_layers::RaiseLayers { layer_ids: vec!["a".into()] }),
        RasterCommand::LowerLayers(semio_s_artifact_raster_raster_editor::commands::arrange_layers::lower_layers::LowerLayers { layer_ids: vec!["a".into()] }),
        RasterCommand::LayersToTop(semio_s_artifact_raster_raster_editor::commands::arrange_layers::layers_to_top::LayersToTop { layer_ids: vec!["a".into()] }),
        RasterCommand::LayersToBottom(semio_s_artifact_raster_raster_editor::commands::arrange_layers::layers_to_bottom::LayersToBottom { layer_ids: vec!["a".into()] }),
        RasterCommand::SelectLayerAbove(semio_s_artifact_raster_raster_editor::commands::arrange_layers::select_layer_above::SelectLayerAbove { layer_ids: vec!["a".into()] }),
        RasterCommand::SelectLayerBelow(semio_s_artifact_raster_raster_editor::commands::arrange_layers::select_layer_below::SelectLayerBelow { layer_ids: vec!["a".into()] }),
        RasterCommand::ExtendLayersAbove(semio_s_artifact_raster_raster_editor::commands::arrange_layers::extend_layers_above::ExtendLayersAbove { layer_ids: vec!["a".into()] }),
        RasterCommand::ExtendLayersBelow(semio_s_artifact_raster_raster_editor::commands::arrange_layers::extend_layers_below::ExtendLayersBelow { layer_ids: vec!["a".into()] }),
        RasterCommand::MergeLayers(semio_s_artifact_raster_raster_editor::commands::merge_layers::MergeLayers { layer_ids: vec!["a".into()] }),
        RasterCommand::ExportBmp(semio_s_artifact_raster_raster_editor::commands::export_bmp::ExportBmp::default()),
        RasterCommand::ExportTiff(semio_s_artifact_raster_raster_editor::commands::export_tiff::ExportTiff::default()),
        RasterCommand::ExportGif(semio_s_artifact_raster_raster_editor::commands::export_gif::ExportGif::default()),
        RasterCommand::ExportWebp(semio_s_artifact_raster_raster_editor::commands::export_webp::ExportWebp::default()),
        RasterCommand::ExportSvg(semio_s_artifact_raster_raster_editor::commands::export_svg::ExportSvg {}),
        RasterCommand::ExportPdf(semio_s_artifact_raster_raster_editor::commands::export_pdf::ExportPdf {}),
        RasterCommand::ExportJson(semio_s_artifact_raster_raster_editor::commands::export_json::ExportJson {}),
        RasterCommand::ExportPsd(semio_s_artifact_raster_raster_editor::commands::export_psd::ExportPsd {}),
        RasterCommand::TransformLayer(semio_s_artifact_raster_raster_editor::commands::transform_layer::TransformLayer { layer_id: "l1".into(), controls: transform_controls() }),
        RasterCommand::TransformSelection(semio_s_artifact_raster_raster_editor::commands::transform_selection::TransformSelection { layer_id: "l1".into(), target: "pixels".into(), controls: transform_controls(), filter: "bicubic".into() }),
        RasterCommand::NudgeLayer(semio_s_artifact_raster_raster_editor::commands::nudge_layer::NudgeLayer { layer_id: "paint".into(), dx: 1.0, dy: -10.0 }),
        RasterCommand::ResizeImage(semio_s_artifact_raster_raster_editor::commands::resize_image::ResizeImage { width: 64, height: 48, filter: "lanczos".into(), constrain: true }),
        RasterCommand::ChangeCanvasSize(semio_s_artifact_raster_raster_editor::commands::change_canvas_size::ChangeCanvasSize { width: 64, height: 48, anchor: "center".into(), constrain: false }),
        RasterCommand::CropCanvas(semio_s_artifact_raster_raster_editor::commands::crop_canvas::CropCanvas { x: -1.5, y: 2.0, width: 3, height: 4 }),
        RasterCommand::PaintGradient(semio_s_artifact_raster_raster_editor::commands::paint_gradient::PaintGradient { layer_id: "l1".into(), shape: "linear".into(), start_x: 0.0, start_y: 0.0, end_x: 8.0, end_y: 4.0, dither: true, press: None }),
        RasterCommand::RetouchStroke(semio_s_artifact_raster_raster_editor::commands::retouch_stroke::RetouchStroke { layer_id: "l1".into(), kind: "clone".into(), offset_x: 4.0, offset_y: -2.0, range: "midtones".into(), xs: vec![1.0, 2.0], ys: vec![3.0, 4.0], path: Vec::new(), press: None }),
        RasterCommand::IncreaseBrushHardness(semio_s_artifact_raster_raster_editor::commands::increase_brush_hardness::IncreaseBrushHardness {}),
        RasterCommand::DecreaseBrushHardness(semio_s_artifact_raster_raster_editor::commands::decrease_brush_hardness::DecreaseBrushHardness {}),
        RasterCommand::ResetColors(semio_s_artifact_raster_raster_editor::commands::reset_colors::ResetColors {}),
        RasterCommand::ZoomIn(semio_s_artifact_raster_raster_editor::commands::zoom_in::ZoomIn {}),
        RasterCommand::ZoomOut(semio_s_artifact_raster_raster_editor::commands::zoom_out::ZoomOut {}),
        RasterCommand::ZoomToActualSize(semio_s_artifact_raster_raster_editor::commands::zoom_to_actual_size::ZoomToActualSize {}),
        RasterCommand::ZoomToFit(semio_s_artifact_raster_raster_editor::commands::zoom_to_fit::ZoomToFit {}),
        RasterCommand::SetViewAid(semio_s_artifact_raster_raster_editor::commands::set_view_aid::SetViewAid { field: "grid".into(), value: "toggle".into() }),
        RasterCommand::AddGuide(semio_s_artifact_raster_raster_editor::commands::add_guide::AddGuide { axis: "vertical".into(), value: 4.0 }),
        RasterCommand::MoveGuide(semio_s_artifact_raster_raster_editor::commands::move_guide::MoveGuide { index: 0, value: 8.0 }),
        RasterCommand::RemoveGuide(semio_s_artifact_raster_raster_editor::commands::remove_guide::RemoveGuide { index: 0 }),
        RasterCommand::ClearGuides(semio_s_artifact_raster_raster_editor::commands::clear_guides::ClearGuides {}),
        RasterCommand::SetSizeOption(semio_s_artifact_raster_raster_editor::commands::set_size_option::SetSizeOption { field: "canvasWidth".into(), value: "640".into() }),
        RasterCommand::SetPaintTool(semio_s_artifact_raster_raster_editor::commands::set_paint_tool::SetPaintTool { name: "gradientShape".into(), value: semio_framework_value::DslValue::String("radial".into()) }),
        RasterCommand::AddTextLayer(semio_s_artifact_raster_raster_editor::commands::add_text_layer::AddTextLayer { x: 1.0, y: 2.0, text: "a".into(), ..Default::default() }),
        RasterCommand::AddShapeLayer(semio_s_artifact_raster_raster_editor::commands::add_shape_layer::AddShapeLayer { shape: "rectangle".into(), x1: 1.0, y1: 2.0, x2: 3.0, y2: 4.0, ..Default::default() }),
        RasterCommand::EditLayerContent(semio_s_artifact_raster_raster_editor::commands::edit_layer_content::EditLayerContent { layer_id: "l1".into(), text: Some("b".into()), ..Default::default() }),
        RasterCommand::RasterizeLayer(semio_s_artifact_raster_raster_editor::commands::rasterize_layer::RasterizeLayer { layer_id: "l1".into() }),
        RasterCommand::CommitTextEdit(semio_s_artifact_raster_raster_editor::commands::commit_text_edit::CommitTextEdit { id: "layer:l1".into(), value: "b".into() }),
        RasterCommand::SetShapeKind(semio_s_artifact_raster_raster_editor::commands::set_shape_kind::SetShapeKind { value: "ellipse".into() }),
        RasterCommand::BeginTextEdit(semio_s_artifact_raster_raster_editor::commands::begin_text_edit::BeginTextEdit { id: "layer:l1".into() }),
        RasterCommand::CancelTextEdit(semio_s_artifact_raster_raster_editor::commands::cancel_text_edit::CancelTextEdit {}),
        RasterCommand::TransformCanvas(semio_s_artifact_raster_raster_editor::commands::transform_canvas::TransformCanvas { operation: "rotateClockwise".into() }),
        RasterCommand::StrokeSelection(semio_s_artifact_raster_raster_editor::commands::stroke_selection::StrokeSelection { layer_id: "l1".into() }),
        RasterCommand::StrokeShape(semio_s_artifact_raster_raster_editor::commands::stroke_shape::StrokeShape { layer_id: "l1".into() }),
        RasterCommand::SelectOpaquePixels(semio_s_artifact_raster_raster_editor::commands::select_opaque_pixels::SelectOpaquePixels {}),
        RasterCommand::NextBrushPreset(semio_s_artifact_raster_raster_editor::commands::next_brush_preset::NextBrushPreset {}),
        RasterCommand::PreviousBrushPreset(semio_s_artifact_raster_raster_editor::commands::previous_brush_preset::PreviousBrushPreset {}),
    ]
}

/// ⚖️ Every command has one exact factory proof and publication lane; PNG export is resumable and host-only.
#[semio_framework_async_macros::async_test]
async fn retained_route_dispositions_are_exact_and_exhaustive() {
    use semio_framework::{ToolCancellationPolicy, ToolExecutionShape, ToolJobFactory};
    use semio_plugin::ArtifactOwnedToolJobFactory;
    use std::collections::BTreeSet;
    assert_eq!(RASTER_RETAINED_TOOL_IDS.len(), 76);
    assert_eq!(<RasterPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().len(), 111);
    assert_eq!(RasterRetainedCommandJobFactory::PUBLICATION_CONTRACTS.len(), 76);
    assert_eq!(raster_retained_contract().shape, ToolExecutionShape::BoundedFirstStep);
    assert_eq!(raster_retained_contract().cancellation, ToolCancellationPolicy::PerOperation);

    let retained: BTreeSet<&str> = RASTER_RETAINED_TOOL_IDS.iter().copied().chain(RASTER_PIXEL_EDIT_TOOL_IDS.iter().copied()).chain(RASTER_LAYER_BAKE_TOOL_IDS.iter().copied()).chain(RASTER_GEOMETRY_TOOL_IDS.iter().copied()).chain(RASTER_STROKE_TOOL_IDS.iter().copied()).chain(["exportPng","exportJpeg","exportBmp","exportTiff","exportGif","exportWebp","exportSvg","exportPdf","exportJson","selectPixels","maskFromSelection","importPngFile"]).collect();
    let pixels=RasterPixelEditJobFactory::new(RASTER_PLAY_CONTROLLER_ID).execution_contract();assert_eq!(pixels.shape,ToolExecutionShape::Resumable);assert_eq!(pixels,raster_pixel_edit_contract());assert_eq!(RasterPixelEditJobFactory::PUBLICATION_CONTRACTS.len(),5);for id in RASTER_PIXEL_EDIT_TOOL_IDS{assert!(!RASTER_RETAINED_TOOL_IDS.contains(id));let lanes=match *id{"paintStroke"=>&[ArtifactToolPublicationLane::Artifact,ArtifactToolPublicationLane::Config,ArtifactToolPublicationLane::WindowTransient][..],_=>&[ArtifactToolPublicationLane::Artifact,ArtifactToolPublicationLane::Config][..]};assert!(RasterPixelEditJobFactory::PUBLICATION_CONTRACTS.iter().any(|contract|contract.tool_id==*id&&contract.lanes==lanes));}
    let bake_fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🎮️commands/🥞️flatten-layers/🧪️tests/execution.json")).unwrap();let bake=RasterLayerBakeJobFactory::new(RASTER_PLAY_CONTROLLER_ID).execution_contract();
    assert_eq!(bake.shape,ToolExecutionShape::Resumable);assert_eq!(bake.max_raw_wire_bytes,bake_fixture["maximumRawBytes"].as_u64().unwrap() as usize);assert_eq!(bake.max_work_units_per_step,bake_fixture["maximumWorkUnitsPerStep"].as_u64().unwrap());assert_eq!(bake.max_output_bytes,bake_fixture["maximumOutputBytes"].as_u64().unwrap() as usize);
    let bound=bake_fixture["maximumPixels"].as_u64().unwrap()*bake_fixture["channels"].as_u64().unwrap()*bake_fixture["maximumEncodedBytesPerSample"].as_u64().unwrap()+bake_fixture["maximumLayerNodes"].as_u64().unwrap()*(bake_fixture["maximumIdentifierUtf8Bytes"].as_u64().unwrap()*bake_fixture["maximumEscapedBytesPerUtf8Byte"].as_u64().unwrap()+bake_fixture["maximumLayerRowSyntaxBytes"].as_u64().unwrap())+bake_fixture["maximumAssetEntries"].as_u64().unwrap()*(bake_fixture["maximumIdentifierUtf8Bytes"].as_u64().unwrap()*bake_fixture["maximumEscapedBytesPerUtf8Byte"].as_u64().unwrap()+bake_fixture["maximumAssetRowSyntaxBytes"].as_u64().unwrap())+bake_fixture["fixedHeaderBytes"].as_u64().unwrap();assert_eq!(bake.max_output_bytes,bound as usize);
    assert_eq!(bake_fixture["maximumSelectedLayerNodes"],1024);assert_eq!(bake_fixture["maximumLayerNodes"],4096);
    assert_eq!(RasterGeometryJobFactory::new(RASTER_PLAY_CONTROLLER_ID).execution_contract(),raster_geometry_contract());assert_eq!(RasterGeometryJobFactory::PUBLICATION_CONTRACTS.len(),RASTER_GEOMETRY_TOOL_IDS.len());for id in RASTER_GEOMETRY_TOOL_IDS{let expected:&[ArtifactToolPublicationLane]=if ["transformSelection","nudgeLayer"].contains(id){&[ArtifactToolPublicationLane::Artifact,ArtifactToolPublicationLane::Config]}else{&[ArtifactToolPublicationLane::Artifact]};assert!(RasterGeometryJobFactory::PUBLICATION_CONTRACTS.iter().any(|contract|contract.tool_id==*id&&contract.lanes==expected),"{id} publication lanes");assert!(!RASTER_RETAINED_TOOL_IDS.contains(id));}
    assert_eq!(RasterLayerBakeJobFactory::PUBLICATION_CONTRACTS.len(),9);for id in RASTER_LAYER_BAKE_TOOL_IDS{assert!(RasterLayerBakeJobFactory::PUBLICATION_CONTRACTS.iter().any(|contract|contract.tool_id==*id&&contract.lanes==if *id=="commitTextEdit"{&[ArtifactToolPublicationLane::Artifact,ArtifactToolPublicationLane::Config][..]}else{&[ArtifactToolPublicationLane::Artifact][..]}));assert!(!RASTER_RETAINED_TOOL_IDS.contains(id));}
    let selection=RasterSelectPixelsJobFactory::new(RASTER_PLAY_CONTROLLER_ID).execution_contract();assert_eq!(selection.shape,ToolExecutionShape::Resumable);assert!(selection.max_raw_wire_bytes>1024*1024);assert_eq!(RasterSelectPixelsJobFactory::PUBLICATION_CONTRACTS[0].lanes,&[ArtifactToolPublicationLane::Config]);
    let selection_execution:serde_json::Value=serde_json::from_str(include_str!("../../../🎮️commands/🎯️select-pixels/🧪️tests/execution.json")).unwrap();assert_eq!(selection.max_raw_wire_bytes,selection_execution["maximumRawBytes"].as_u64().unwrap()as usize);assert_eq!(selection.max_work_units_per_step,selection_execution["maximumWorkUnitsPerStep"].as_u64().unwrap());assert_eq!(selection.max_output_bytes,selection_execution["maximumOutputBytes"].as_u64().unwrap()as usize);assert_eq!(selection.max_step_micros,selection_execution["maximumStepMicros"].as_u64().unwrap()as u32);
    let mask_fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🎮️commands/🎭️mask-from-selection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let metadata=&mask_fixture["execution"];
    let mask=RasterMaskSelectionJobFactory::new(RASTER_PLAY_CONTROLLER_ID).execution_contract();assert_eq!(mask.shape,ToolExecutionShape::Resumable);assert_eq!(mask.max_raw_wire_bytes,metadata["maximumRawBytes"].as_u64().unwrap() as usize);assert_eq!(mask.max_output_bytes,metadata["maximumOutputBytes"].as_u64().unwrap() as usize);assert_eq!(mask.max_output_bytes,metadata["maximumPixels"].as_u64().unwrap() as usize*metadata["channels"].as_u64().unwrap() as usize*metadata["maximumEncodedBytesPerSample"].as_u64().unwrap() as usize+metadata["maximumOutputEscapedFields"].as_u64().unwrap() as usize*metadata["maximumFieldUtf8Bytes"].as_u64().unwrap() as usize*metadata["maximumEscapedBytesPerUtf8Byte"].as_u64().unwrap() as usize+metadata["headerBytes"].as_u64().unwrap() as usize);assert_eq!(mask.max_raw_wire_bytes,metadata["fixedInputHeaderBytes"].as_u64().unwrap() as usize+metadata["maximumInputEscapedFields"].as_u64().unwrap() as usize*metadata["maximumFieldUtf8Bytes"].as_u64().unwrap() as usize*metadata["maximumEscapedBytesPerUtf8Byte"].as_u64().unwrap() as usize);assert_eq!(RasterMaskSelectionJobFactory::PUBLICATION_CONTRACTS.len(),1);assert_eq!(RasterMaskSelectionJobFactory::PUBLICATION_CONTRACTS[0].tool_id,"maskFromSelection");assert_eq!(RasterMaskSelectionJobFactory::PUBLICATION_CONTRACTS[0].lanes,&[ArtifactToolPublicationLane::Artifact]);
    assert!(!RasterRetainedCommandJobFactory::PUBLICATION_CONTRACTS.iter().any(|contract|contract.tool_id=="maskFromSelection"));
    assert_eq!(semio_s_artifact_raster_raster_editor::media_export::RasterDownloadJobFactory::new(RASTER_PLAY_CONTROLLER_ID).execution_contract().shape,ToolExecutionShape::Resumable);
    assert_eq!(semio_s_artifact_raster_raster_editor::media_export::RasterDownloadJobFactory::PUBLICATION_CONTRACTS[0].lanes,&[ArtifactToolPublicationLane::HostOnly]);
    assert_eq!(retained, every_command().iter().map(RasterCommand::command_id).collect::<BTreeSet<_>>(), "every RasterCommand row must be a retained route");
    assert_eq!(retained, RasterCommand::TOOL_JOB_IDS.iter().copied().collect::<BTreeSet<_>>(), "the retained table must equal the generated tool-job id set");

    let artifact_lane: BTreeSet<&str> = ["editLayerStyle", "toggleDropShadow", "toggleOutline", "addLayer", "dropLayerKind", "setLayerVisible", "toggleLayerVisible", "deleteLayer", "duplicateLayer", "deleteSelection", "duplicateSelection", "patchLayer", "patchLayers", "moveLayer", "setActiveExample", "paintStroke", "fillRegion", "applyFilter", "transformImage", "fillSelection", "maskFromSelection", "flattenLayers", "mergeDown", "groupLayers", "ungroupLayers", "raiseLayers", "lowerLayers", "layersToTop", "layersToBottom", "paintGradient", "magicErase", "retouchStroke", "addGuide", "moveGuide", "removeGuide", "clearGuides"].into_iter().collect();
    for tool_id in RASTER_RETAINED_TOOL_IDS {
        let contract = RasterRetainedCommandJobFactory::PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == *tool_id).unwrap_or_else(|| panic!("publication contract for {tool_id}"));
        let expected: &[ArtifactToolPublicationLane] = match *tool_id {
            "importCubeFile" => &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::HostOnly],
            "paintStroke" => &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient],
            "importPng" | "importCube" | "selectOpaquePixels" | "selectAllPixels" | "deselectPixels" | "invertPixelSelection" | "selectLayerAbove" | "selectLayerBelow" | "extendLayersAbove" | "extendLayersBelow" => &[ArtifactToolPublicationLane::HostOnly],
            id if artifact_lane.contains(id) => &[ArtifactToolPublicationLane::Artifact],
            "setSelectionMerge" | "recenterComposite" | "setCompositeViewport" | "setCamera" | "setCameraZoom" | "zoomIn" | "zoomOut" | "zoomToActualSize" | "zoomToFit" => &[ArtifactToolPublicationLane::WindowConfig],
            _ => &[ArtifactToolPublicationLane::Config],
        };
        assert_eq!(contract.lanes, expected, "{tool_id} publishes into exactly its lanes");
    }
    assert!(<RasterPlayApp as ArtifactEditor>::build_artifact_store_one_item_preparation_factory().is_some(), "the Artifact lane is rejected outright without a document one-item preparation factory");
    assert!(<RasterPlayApp as ArtifactEditor>::build_config_store_one_item_preparation_factory().is_some(), "the Config lane is rejected outright without a config one-item preparation factory");

    let definition = create_raster_app();
    let pan = definition.utilities.iter().find(|utility| utility.id == "panCanvas").expect("window pan utility");
    assert!(pan.allows_actions_while_active, "Pan leaves window actions available");
    for window in &definition.window_kinds {
        for id in ["setCamera", "setCameraZoom"] {
            assert!(window.actions.iter().any(|action| action.id == id && matches!(action.kind, ActionKind::View)), "{id} must be a window view action");
        }
    }
    assert!(!definition.actions.iter().any(|action| ["setCamera", "setCameraZoom", "setCompositeViewport"].contains(&action.id.as_str())));
    let tool_options: Vec<(String, Vec<String>)> = serde_json::from_str(include_str!("../../../🎭️modes/✏️edit/🧪️tests/🧫️fixtures/tool-options.json")).unwrap();
    let app_options = tool_options.iter().flat_map(|(_, commands)| commands.iter().map(String::as_str))
        .chain(["setFilterKind", "setFilterParameter", "setImageGrid"]);
    for id in app_options {
        assert!(definition.commands.iter().any(|command| command.id == id && matches!(command.kind, ActionKind::View)), "app option {id} needs a view command");
        assert!(!definition.actions.iter().chain(definition.window_kinds.iter().flat_map(|window| &window.actions)).any(|action| action.id == id));
    }
    let pixel_fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎮️commands/🖼️pixel-edit/🧪️tests/execution.json")).unwrap();
    for id in pixel_fixture["tools"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()) {
        assert!(definition.commands.iter().any(|command| command.id == id), "document edit {id} must be an app command");
        assert!(!definition.actions.iter().any(|action| action.id == id), "document edit {id} must not be a window action");
    }
    let declared: Vec<(&str, InteractiveJobClassification)> = definition
        .actions
        .iter()
        .chain(definition.window_kinds.iter().flat_map(|window| window.actions.iter()))
        .map(|action| (action.id.as_str(), action.semantics.execution.interactive_job))
        .chain(definition.commands.iter().map(|command| (command.id.as_str(), command.semantics.execution.interactive_job)))
        .collect();
    for tool_id in RASTER_RETAINED_TOOL_IDS {
        let (_, job) = declared.iter().find(|(id, _)| id == tool_id).unwrap_or_else(|| panic!("action or command {tool_id} declared"));
        assert_eq!(*job, InteractiveJobClassification::Migrated, "{tool_id} must be UI-dispatchable");
    }
    for (id, job) in &declared {
        assert_ne!(*job, InteractiveJobClassification::Unclassified, "verb {id} is unclassified");
    }

    let migrated_ids: BTreeSet<&str> = declared.iter().filter(|(_, job)| *job == InteractiveJobClassification::Migrated).map(|(id, _)| *id).collect();
    assert_eq!(RasterCommand::TOOL_JOB_IDS.iter().copied().filter(|tool_id| migrated_ids.contains(tool_id)).collect::<BTreeSet<_>>(), retained, "every registered proof must be Migrated, and every Migrated tool-job row must be proven");
}

/// ⚖️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// 🎫️ Every `app_commands!` row's wire keyword must be distinct — the cross-cutting invariant the
/// macro exists to hold.
#[semio_framework_async_macros::async_test]
async fn command_wire_keywords_are_unique_across_every_row() {
    let commands = every_command();
    assert_eq!(commands.len(), 111, "every RasterCommand row must be covered by every_command()");
    let mut keywords: Vec<String> = commands.iter().map(|command| protocol::OpText::print_op(command).split(' ').next().unwrap_or_default().to_string()).collect();
    keywords.sort();
    keywords.dedup();
    assert_eq!(keywords.len(), commands.len(), "every row's wire keyword must be distinct");
}

/// ⚖️ The first token is the row’s declared DSL keyword.
#[semio_framework_async_macros::async_test]
async fn every_printed_op_line_starts_with_the_rows_declared_wire_keyword() {
    let expectations: Vec<(&str, RasterCommand)> = every_command()
        .into_iter()
        .map(|command| {
            let keyword: &'static str = match &command {
                RasterCommand::ExportPng(_) => "export-png",
                RasterCommand::ExportJpeg(_) => "export-jpeg",
                RasterCommand::ExportBmp(_) => "export-bmp",
                RasterCommand::ExportTiff(_) => "export-tiff",
                RasterCommand::ExportGif(_) => "export-gif",
                RasterCommand::ExportWebp(_) => "export-webp",
                RasterCommand::ExportSvg(_) => "export-svg",
                RasterCommand::ExportPdf(_) => "export-pdf",
                RasterCommand::ExportJson(_) => "export-json",
                RasterCommand::ExportPsd(_) => "export-psd",
                RasterCommand::ImportPng(_) => "import-png",
                RasterCommand::ImportPngFile(_) => "import-png-file",
                RasterCommand::PaintStroke(_) => "paint-stroke",
                RasterCommand::FillRegion(_) => "fill-region",
                RasterCommand::MagicErase(_) => "magic-erase",
                RasterCommand::ImportCube(_) => "import-cube",
                RasterCommand::ImportCubeFile(_) => "import-cube-file",
                RasterCommand::ApplyFilter(_) => "apply-filter",
                RasterCommand::TransformImage(_) => "transform-image",
                RasterCommand::FillSelection(_) => "fill-selection",
                RasterCommand::AddLayer(_) => "add-layer",
                RasterCommand::DropLayerKind(_) => "drop-layer-kind",
                RasterCommand::SetLayerVisible(_) => "set-layer-visible",
                RasterCommand::ToggleLayerVisible(_) => "toggle-layer-visible",
                RasterCommand::DeleteLayer(_) => "delete-layer",
                RasterCommand::DuplicateLayer(_) => "duplicate-layer",
                RasterCommand::PatchLayer(_) => "patch-layer",
                RasterCommand::PatchLayers(_) => "patch-layers",
                RasterCommand::MoveLayer(_) => "move-layer",
                RasterCommand::SetBrushSize(_) => "brush-size",
                RasterCommand::SetBrushOpacity(_) => "brush-opacity",
                RasterCommand::SetBrushColor(_) => "brush-color",
                RasterCommand::SetBrushHardness(_) => "brush-hardness",
                RasterCommand::SetPaintTarget(_)=>"paint-target",
                RasterCommand::SetMaskValue(_)=>"mask-value",
                RasterCommand::SetFillTolerance(_) => "fill-tolerance",
                RasterCommand::SetFilterKind(_) => "filter-kind",
                RasterCommand::SetFilterParameter(_) => "filter-parameter",
                RasterCommand::SetImageGrid(_) => "image-grid",
                RasterCommand::SetSelectionRadius(_) => "selection-radius",
                RasterCommand::SetSelectionMerge(_) => "selection-merge",
                RasterCommand::RecenterComposite(_) => "recenter-composite",
                RasterCommand::SelectPixels(_)=>"select-pixels",
                RasterCommand::SetCompositeViewport(_) => "composite-viewport",
                RasterCommand::SetCamera(_) => "camera",
                RasterCommand::SetCameraZoom(_) => "camera-zoom",
                RasterCommand::SetActiveExample(_) => "set-active-example",
                RasterCommand::FlattenLayers(_) => "flatten-layers",
                RasterCommand::MergeDown(_) => "merge-down",
                RasterCommand::MaskFromSelection(_) => "mask-from-selection",
                RasterCommand::DeleteSelection(_) => "delete-selection",
                RasterCommand::DuplicateSelection(_) => "duplicate-selection",
                RasterCommand::SelectAllPixels(_) => "select-all-pixels",
                RasterCommand::DeselectPixels(_) => "deselect-pixels",
                RasterCommand::InvertPixelSelection(_) => "invert-pixel-selection",
                RasterCommand::IncreaseBrushSize(_) => "increase-brush-size",
                RasterCommand::DecreaseBrushSize(_) => "decrease-brush-size",
                RasterCommand::SwapColors(_) => "swap-colors",
                RasterCommand::EditLayerStyle(_) => "layer-style",
                RasterCommand::ToggleDropShadow(_) => "drop-shadow",
                RasterCommand::ToggleOutline(_) => "outline",
                RasterCommand::CopyLayerStyle(_) => "copy-layer-style",
                RasterCommand::PasteLayerStyle(_) => "paste-layer-style",
                RasterCommand::ClearLayerStyle(_) => "clear-layer-style",
                RasterCommand::IncreaseBrushHardness(_) => "increase-brush-hardness",
                RasterCommand::DecreaseBrushHardness(_) => "decrease-brush-hardness",
                RasterCommand::ResetColors(_) => "reset-colors",
                RasterCommand::ZoomIn(_) => "zoom-in",
                RasterCommand::ZoomOut(_) => "zoom-out",
                RasterCommand::ZoomToActualSize(_) => "zoom-to-actual-size",
                RasterCommand::ZoomToFit(_) => "zoom-to-fit",
                RasterCommand::SetSecondaryColor(_) => "secondary-color",
                RasterCommand::GroupLayers(_) => "group-layers",
                RasterCommand::UngroupLayers(_) => "ungroup-layers",
                RasterCommand::RaiseLayers(_) => "raise-layers",
                RasterCommand::LowerLayers(_) => "lower-layers",
                RasterCommand::LayersToTop(_) => "layers-to-top",
                RasterCommand::LayersToBottom(_) => "layers-to-bottom",
                RasterCommand::SelectLayerAbove(_) => "select-layer-above",
                RasterCommand::SelectLayerBelow(_) => "select-layer-below",
                RasterCommand::ExtendLayersAbove(_) => "extend-layers-above",
                RasterCommand::ExtendLayersBelow(_) => "extend-layers-below",
                RasterCommand::MergeLayers(_) => "merge-layers",
                RasterCommand::TransformLayer(_) => "transform-layer",
                RasterCommand::TransformSelection(_) => "transform-selection",
                RasterCommand::NudgeLayer(_) => "nudge-layer",
                RasterCommand::ResizeImage(_) => "resize-image",
                RasterCommand::ChangeCanvasSize(_) => "change-canvas-size",
                RasterCommand::CropCanvas(_) => "crop-canvas",
                RasterCommand::TransformCanvas(_) => "transform-canvas",
                RasterCommand::PaintGradient(_) => "paint-gradient",
                RasterCommand::RetouchStroke(_) => "retouch-stroke",
                RasterCommand::SetPaintTool(_) => "paint-tool",
                RasterCommand::SetViewAid(_) => "view-aid",
                RasterCommand::AddGuide(_) => "add-guide",
                RasterCommand::MoveGuide(_) => "move-guide",
                RasterCommand::RemoveGuide(_) => "remove-guide",
                RasterCommand::ClearGuides(_) => "clear-guides",
                RasterCommand::SetSizeOption(_) => "size-option",
                RasterCommand::AddTextLayer(_) => "add-text-layer",
                RasterCommand::AddShapeLayer(_) => "add-shape-layer",
                RasterCommand::EditLayerContent(_) => "edit-layer-content",
                RasterCommand::RasterizeLayer(_) => "rasterize-layer",
                RasterCommand::CommitTextEdit(_) => "commit-text-edit",
                RasterCommand::SetShapeKind(_) => "shape-kind",
                RasterCommand::BeginTextEdit(_) => "begin-text-edit",
                RasterCommand::CancelTextEdit(_) => "cancel-text-edit",
                RasterCommand::StrokeSelection(_) => "stroke-selection",
                RasterCommand::StrokeShape(_) => "stroke-shape",
                RasterCommand::SelectOpaquePixels(_) => "select-opaque-pixels",
                RasterCommand::NextBrushPreset(_) => "next-brush-preset",
                RasterCommand::PreviousBrushPreset(_) => "previous-brush-preset",
            };
            (keyword, command)
        })
        .collect();
    for (expected_keyword, command) in expectations {
        let printed = protocol::OpText::print_op(&command);
        assert_eq!(printed.split(' ').next().unwrap_or_default(), expected_keyword, "wire keyword drifted for {command:?}: {printed:?}");
    }
}

/// ⚖️ Optional-field rows pin their declared text and binary ordinals.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_declared_wire_bytes() {
    let cases: [(RasterCommand, &str, &str); 1] = [(RasterCommand::SetLayerVisible(semio_s_artifact_raster_raster_editor::commands::set_layer_visible::SetLayerVisible { layer_id: "l1".into(), visible: None }), "set-layer-visible set-layer-visible layer-id=l1", "010201026c3101000600")];
    for (command, text, hex) in cases {
        assert_eq!(protocol::OpText::print_op(&command), text, "printed text drifted for {command:?}");
        let bytes = protocol::OpBinary::encode_op(&command).expect("encode");
        assert_eq!(bytes.iter().map(|b| format!("{b:02x}")).collect::<String>(), hex, "binary bytes drifted for {command:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_across_every_row() {
    let mut seen = std::collections::HashSet::new();
    for command in every_command() {
        assert!(seen.insert(command.command_id().to_string()), "duplicate command_id {}", command.command_id());
    }
}

//#region 🔖️ActionBridge
/// 🌉️ Shell action IDs and camelCase payloads round-trip through the editor bridge.
#[test]
fn command_from_action_round_trips_every_command_id() {
    for command in every_command() {
        let id = command.command_id();
        let args = semio_framework_value::ToValue::to_value(&command);
        let payload = match &args {
            semio_framework_value::DslValue::Object(entries) if entries.len() == 1 => entries[0].1.clone(),
            other => other.clone(),
        };
        let camel = camel_case_keys(&payload);
        let bridged = <RasterPlayApp as semio_plugin::ArtifactEditor>::command_from_action(id, &mut Some(camel), &mut None).unwrap_or_else(|error| panic!("action {id} failed to bridge: {}", error.message));
        assert_eq!(bridged.command_id(), id, "command_id mismatch for action {id}");
        assert_eq!(bridged, command, "payload mismatch for action {id}");
    }
    assert!(<RasterPlayApp as semio_plugin::ArtifactEditor>::command_from_action("nonsense", &mut None, &mut None).is_err());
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

/// 🧱️ The tree/host verbs' own spellings (bare `id`, `exampleId`, the Paint2dHost's `{camera:{…}}`)
/// reach the same rows.
#[test]
fn command_from_action_bridges_host_spellings() {
    let args = |json: &str| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture JSON"));
    let bridge = |action: &str, json: &str| <RasterPlayApp as semio_plugin::ArtifactEditor>::command_from_action(action, &mut Some(args(json)), &mut None).expect(action);
    assert_eq!(bridge("maskFromSelection",r#"{"layerId":"paint","expectedImageKey":null}"#),RasterCommand::MaskFromSelection(semio_s_artifact_raster_raster_editor::commands::mask_from_selection::MaskFromSelection {layer_id:"paint".into(),expected_image_key:None}));
    for json in [r#"{"layerId":"paint","expectedImageKey":null,"selection":[]}"#,r#"{"layerId":"paint","selection":[]}"#] {assert!(<RasterPlayApp as semio_plugin::ArtifactEditor>::command_from_action("maskFromSelection",&mut Some(args(json)),&mut None).is_err());}
    assert_eq!(bridge("setActiveExample", r#"{"exampleId":"demo"}"#), RasterCommand::SetActiveExample(semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample { example_id: "demo".into() }));
    assert_eq!(bridge("deleteLayer", r#"{"id":"layer-1"}"#), RasterCommand::DeleteLayer(semio_s_artifact_raster_raster_editor::commands::delete_layer::DeleteLayer { layer_id: "layer-1".into() }));
    assert_eq!(bridge("setCamera", r#"{"camera":{"x":1,"y":2,"zoom":3}}"#), RasterCommand::SetCamera(semio_s_artifact_raster_raster_editor::commands::camera::set_camera::SetCamera { camera: semio_s_artifact_raster_raster_model::RasterCamera { x: 1.0, y: 2.0, zoom: 3.0 } }));
    assert_eq!(bridge("setCompositeViewport", r#"{"width":640,"height":480}"#), RasterCommand::SetCompositeViewport(semio_s_artifact_raster_raster_editor::commands::set_composite_viewport::SetCompositeViewport { width: 640.0, height: 480.0 }));
    assert_eq!(bridge("addLayer", r#"{"kind":"pixel"}"#), RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() }));
    assert_eq!(bridge("setFilterParameter", r#"{"name":"amount","value":"1.25"}"#), RasterCommand::SetFilterParameter(semio_s_artifact_raster_raster_editor::commands::set_filter_parameter::SetFilterParameter { name: "amount".into(), value: semio_framework_value::DslValue::float(1.25) }));
}
//#endregion 🔖️ActionBridge
#[test]
fn independent_json_serializer_fits_bake_and_mask_field_envelopes() {
    let bake:serde_json::Value=serde_json::from_str(include_str!("../../../🎮️commands/🥞️flatten-layers/🧪️tests/execution.json")).unwrap();
    let mask:serde_json::Value=serde_json::from_str(include_str!("../../../🎮️commands/🎭️mask-from-selection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let maximum=bake["maximumIdentifierUtf8Bytes"].as_u64().unwrap() as usize;
    for character in (0..32).map(char::from).chain(['"','\\','é','🖨']) {
        let field=character.to_string().repeat(maximum/character.len_utf8());
        let quoted=serde_json::to_string(&field).unwrap();
        assert!(quoted.len()<=maximum*6+2);
        let deletion=serde_json::to_vec(&serde_json::json!({"deleteLayer":{"layerId":field}})).unwrap();
        assert!(deletion.len()<=maximum*6+bake["maximumLayerRowSyntaxBytes"].as_u64().unwrap() as usize);
        let removal=serde_json::to_vec(&serde_json::json!({"removeLayerAsset":{"assetId":field}})).unwrap();
        assert!(removal.len()<=maximum*6+bake["maximumAssetRowSyntaxBytes"].as_u64().unwrap() as usize);
        let action=serde_json::to_vec(&serde_json::json!({"layerId":field,"expectedImageKey":field,"windowId":field})).unwrap();
        assert!(action.len()<=mask["execution"]["maximumRawBytes"].as_u64().unwrap() as usize);
    }
    for sample in [0u8,128,255] {
        let encoded=serde_json::to_vec(&vec![sample;4096]).unwrap();
        assert!(encoded.len()<=4096*bake["maximumEncodedBytesPerSample"].as_u64().unwrap() as usize+2);
    }
}

/// 🔢️ Tolerance and radius typed into an input arrive as text and reach the command as whole numbers.
#[test]
fn command_from_action_reads_typed_tolerance_and_radius_as_whole_numbers() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🔁️action-bridge/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let bridge = |row: &serde_json::Value| {
        let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&serde_json::json!({ "value": row["value"] }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        <RasterPlayApp as semio_plugin::ArtifactEditor>::command_from_action(row["action"].as_str().unwrap(), &mut Some(args), &mut None)
    };
    for row in fixture["cases"].as_array().unwrap() {
        let value = row["expected"].as_u64().unwrap() as u32;
        let expected = match row["action"].as_str().unwrap() {
            "setFillTolerance" => RasterCommand::SetFillTolerance(semio_s_artifact_raster_raster_editor::commands::set_fill_tolerance::SetFillTolerance { value }),
            _ => RasterCommand::SetSelectionRadius(semio_s_artifact_raster_raster_editor::commands::set_selection_radius::SetSelectionRadius { value }),
        };
        assert_eq!(bridge(row).unwrap_or_else(|error| panic!("{row}: {}", error.message)), expected, "{row}");
    }
    for row in fixture["refused"].as_array().unwrap() {
        assert!(bridge(row).is_err(), "{row}");
    }
}
