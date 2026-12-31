//! 🎮️ Raster editor commands: the closed `RasterCommand` channel and every command payload behind it.
//!
//! 🔗 The session state and the edit modes arrive from their own crates; the retained work types name no concrete app, so this layer needs nothing from the app that dispatches it.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

use semio_s_artifact_raster_raster_editor_modes::modes;
use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_editor_session::{config, duplicate_layer_plan, layer_selection, merge_down_plan, raster_reset_document_effect, selection};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

//#region 🪢️TaxonomyMounts
#[path = "."]
pub mod commands {
    #[path = "🌈️apply-filter/🦀️.rs"]
    pub mod apply_filter;
    #[path = "🪣️fill-region/🦀️.rs"]
    pub mod fill_region;
    #[path = "🧽️magic-erase/🦀️.rs"]
    pub mod magic_erase;
    #[path = "🫗️fill-selection/🦀️.rs"]
    pub mod fill_selection;
    #[path = "🥞️flatten-layers/🦀️.rs"]
    pub mod flatten_layers;
    #[path = "🎭️mask-from-selection/🦀️.rs"]
    pub mod mask_from_selection;
    #[path = "🫳️merge-down/🦀️.rs"]
    pub mod merge_down;
    #[path = "🖌️paint-stroke/🦀️.rs"]
    pub mod paint_stroke;
    #[path = "🎯️select-pixels/🦀️.rs"]
    pub mod select_pixels;
    #[path = "🔄️transform-image/🦀️.rs"]
    pub mod transform_image;
    #[path = "🧰️work-app/🦀️.rs"]
    pub mod work_app;
    #[path="🖼️pixel-edit/🦀️.rs"]
    pub mod pixel_edit;
    pub use semio_s_artifact_raster_raster_editor_view::commands::{decrease_brush_hardness, increase_brush_hardness, next_brush_preset, previous_brush_preset, reset_colors, set_brush_color, set_brush_opacity, set_composite_viewport, set_fill_tolerance, set_image_grid, set_mask_value, set_selection_merge, set_selection_radius, zoom_in, zoom_out, zoom_to_actual_size, zoom_to_fit};
    pub use semio_s_artifact_raster_raster_editor_view_aids::commands::{add_guide, clear_guides, move_guide, remove_guide, set_view_aid};
    pub use semio_s_artifact_raster_raster_editor_geometry::{change_canvas_size, controls as geometry_controls, crop_canvas, nudge_layer, resize_image, set_size_option, transform_canvas, transform_layer, transform_selection};
    pub use semio_s_artifact_raster_raster_editor_stroke::{stroke_selection, stroke_shape};
    pub use semio_s_artifact_raster_raster_editor_commands_3::commands::select_opaque_pixels;
    pub use semio_s_artifact_raster_raster_editor_commands_paint::commands::{paint_gradient, retouch_stroke, set_filter_kind, set_filter_parameter, set_paint_tool, set_shape_kind, begin_text_edit, cancel_text_edit, import_cube, layer_style};
    pub use semio_s_artifact_raster_raster_editor_content::{add_shape_layer, add_text_layer, commit_text_edit, edit_layer_content, rasterize_layer};
    pub use semio_s_artifact_raster_raster_editor_commands_2::commands::{arrange_layers, merge_layers, delete_selection, duplicate_selection, select_all_pixels, deselect_pixels, invert_pixel_selection, increase_brush_size, decrease_brush_size, swap_colors, set_secondary_color, add_layer, camera, delete_layer, drop_layer_kind, duplicate_layer, export_png, export_jpeg, export_formats, export_bmp, export_tiff, export_gif, export_webp, export_svg, export_pdf, export_psd, export_json, import_png, move_layer, patch_layer, patch_layers, recenter_composite, set_active_example, set_brush_hardness, set_brush_size, set_layer_visible, set_paint_target, toggle_layer_visible};
}
//#endregion 🪢️TaxonomyMounts

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ The sole dispatch surface of the raster app. Each row states the manifest action id and the `dsl` wire keyword.
    /// Row order is the binary variant ordinal: append only, reordering breaks the wire format.
    pub enum RasterCommand for RasterSnapshot, RasterMutation, RasterConfig, RasterConfigMutation {
        "addLayer" as "add-layer" => add_layer::AddLayer,
        "dropLayerKind" as "drop-layer-kind" => drop_layer_kind::DropLayerKind,
        "setLayerVisible" as "set-layer-visible" => set_layer_visible::SetLayerVisible,
        "toggleLayerVisible" as "toggle-layer-visible" => toggle_layer_visible::ToggleLayerVisible,
        "deleteLayer" as "delete-layer" => delete_layer::DeleteLayer,
        "duplicateLayer" as "duplicate-layer" => duplicate_layer::DuplicateLayer,
        "patchLayer" as "patch-layer" => patch_layer::PatchLayer,
        "patchLayers" as "patch-layers" => patch_layers::PatchLayers,
        "moveLayer" as "move-layer" => move_layer::MoveLayer,
        "setBrushSize" as "brush-size" => set_brush_size::SetBrushSize,
        "setBrushOpacity" as "brush-opacity" => set_brush_opacity::SetBrushOpacity,
        "setCompositeViewport" as "composite-viewport" => set_composite_viewport::SetCompositeViewport,
        "setCamera" as "camera" => set_camera::SetCamera,
        "setCameraZoom" as "camera-zoom" => set_camera_zoom::SetCameraZoom,
        "setActiveExample" as "set-active-example" => set_active_example::SetActiveExample,
        "flattenLayers" as "flatten-layers" => flatten_layers::FlattenLayers,
        "mergeDown" as "merge-down" => merge_down::MergeDown,
        "maskFromSelection" as "mask-from-selection" => mask_from_selection::MaskFromSelection,
        "setBrushColor" as "brush-color" => set_brush_color::SetBrushColor,
        "setBrushHardness" as "brush-hardness" => set_brush_hardness::SetBrushHardness,
        "setPaintTarget" as "paint-target" => set_paint_target::SetPaintTarget,
        "setMaskValue" as "mask-value" => set_mask_value::SetMaskValue,
        "exportPng" as "export-png" => export_png::ExportPng,
        "paintStroke" as "paint-stroke" => paint_stroke::PaintStroke,
        "fillRegion" as "fill-region" => fill_region::FillRegion,
        "setFillTolerance" as "fill-tolerance" => set_fill_tolerance::SetFillTolerance,
        "applyFilter" as "apply-filter" => apply_filter::ApplyFilter,
        "transformImage" as "transform-image" => transform_image::TransformImage,
        "fillSelection" as "fill-selection" => fill_selection::FillSelection,
        "setFilterKind" as "filter-kind" => set_filter_kind::SetFilterKind,
        "setFilterParameter" as "filter-parameter" => set_filter_parameter::SetFilterParameter,
        "setImageGrid" as "image-grid" => set_image_grid::SetImageGrid,
        "selectPixels" as "select-pixels" => select_pixels::SelectPixels,
        "setSelectionMerge" as "selection-merge" => set_selection_merge::SetSelectionMerge,
        "recenterComposite" as "recenter-composite" => recenter_composite::RecenterComposite,
        "importPng" as "import-png" => import_png::ImportPng,
        "importPngFile" as "import-png-file" => import_png_file::ImportPngFile,
        "setSelectionRadius" as "selection-radius" => set_selection_radius::SetSelectionRadius,
        "deleteSelection" as "delete-selection" => delete_selection::DeleteSelection,
        "duplicateSelection" as "duplicate-selection" => duplicate_selection::DuplicateSelection,
        "selectAllPixels" as "select-all-pixels" => select_all_pixels::SelectAllPixels,
        "deselectPixels" as "deselect-pixels" => deselect_pixels::DeselectPixels,
        "invertPixelSelection" as "invert-pixel-selection" => invert_pixel_selection::InvertPixelSelection,
        "increaseBrushSize" as "increase-brush-size" => increase_brush_size::IncreaseBrushSize,
        "decreaseBrushSize" as "decrease-brush-size" => decrease_brush_size::DecreaseBrushSize,
        "swapColors" as "swap-colors" => swap_colors::SwapColors,
        "setSecondaryColor" as "secondary-color" => set_secondary_color::SetSecondaryColor,
        "exportJpeg" as "export-jpeg" => export_jpeg::ExportJpeg,
        "groupLayers" as "group-layers" => group_layers::GroupLayers,
        "ungroupLayers" as "ungroup-layers" => ungroup_layers::UngroupLayers,
        "raiseLayers" as "raise-layers" => raise_layers::RaiseLayers,
        "lowerLayers" as "lower-layers" => lower_layers::LowerLayers,
        "layersToTop" as "layers-to-top" => layers_to_top::LayersToTop,
        "layersToBottom" as "layers-to-bottom" => layers_to_bottom::LayersToBottom,
        "selectLayerAbove" as "select-layer-above" => select_layer_above::SelectLayerAbove,
        "selectLayerBelow" as "select-layer-below" => select_layer_below::SelectLayerBelow,
        "extendLayersAbove" as "extend-layers-above" => extend_layers_above::ExtendLayersAbove,
        "extendLayersBelow" as "extend-layers-below" => extend_layers_below::ExtendLayersBelow,
        "mergeLayers" as "merge-layers" => merge_layers::MergeLayers,
        "exportBmp" as "export-bmp" => export_bmp::ExportBmp,
        "exportTiff" as "export-tiff" => export_tiff::ExportTiff,
        "exportGif" as "export-gif" => export_gif::ExportGif,
        "exportWebp" as "export-webp" => export_webp::ExportWebp,
        "exportSvg" as "export-svg" => export_svg::ExportSvg,
        "exportPdf" as "export-pdf" => export_pdf::ExportPdf,
        "exportJson" as "export-json" => export_json::ExportJson,
        "exportPsd" as "export-psd" => export_psd::ExportPsd,
        "transformLayer" as "transform-layer" => transform_layer::TransformLayer,
        "transformSelection" as "transform-selection" => transform_selection::TransformSelection,
        "nudgeLayer" as "nudge-layer" => nudge_layer::NudgeLayer,
        "resizeImage" as "resize-image" => resize_image::ResizeImage,
        "changeCanvasSize" as "change-canvas-size" => change_canvas_size::ChangeCanvasSize,
        "cropCanvas" as "crop-canvas" => crop_canvas::CropCanvas,
        "paintGradient" as "paint-gradient" => paint_gradient::PaintGradient,
        "magicErase" as "magic-erase" => magic_erase::MagicErase,
        "retouchStroke" as "retouch-stroke" => retouch_stroke::RetouchStroke,
        "increaseBrushHardness" as "increase-brush-hardness" => increase_brush_hardness::IncreaseBrushHardness,
        "nextBrushPreset" as "next-brush-preset" => next_brush_preset::NextBrushPreset,
        "previousBrushPreset" as "previous-brush-preset" => previous_brush_preset::PreviousBrushPreset,
        "decreaseBrushHardness" as "decrease-brush-hardness" => decrease_brush_hardness::DecreaseBrushHardness,
        "resetColors" as "reset-colors" => reset_colors::ResetColors,
        "zoomIn" as "zoom-in" => zoom_in::ZoomIn,
        "zoomOut" as "zoom-out" => zoom_out::ZoomOut,
        "zoomToActualSize" as "zoom-to-actual-size" => zoom_to_actual_size::ZoomToActualSize,
        "zoomToFit" as "zoom-to-fit" => zoom_to_fit::ZoomToFit,
        "setViewAid" as "view-aid" => set_view_aid::SetViewAid,
        "addGuide" as "add-guide" => add_guide::AddGuide,
        "moveGuide" as "move-guide" => move_guide::MoveGuide,
        "removeGuide" as "remove-guide" => remove_guide::RemoveGuide,
        "clearGuides" as "clear-guides" => clear_guides::ClearGuides,
        "setSizeOption" as "size-option" => set_size_option::SetSizeOption,
        "setPaintTool" as "paint-tool" => set_paint_tool::SetPaintTool,
        "addTextLayer" as "add-text-layer" => add_text_layer::AddTextLayer,
        "addShapeLayer" as "add-shape-layer" => add_shape_layer::AddShapeLayer,
        "editLayerContent" as "edit-layer-content" => edit_layer_content::EditLayerContent,
        "rasterizeLayer" as "rasterize-layer" => rasterize_layer::RasterizeLayer,
        "commitTextEdit" as "commit-text-edit" => commit_text_edit::CommitTextEdit,
        "setShapeKind" as "shape-kind" => set_shape_kind::SetShapeKind,
        "beginTextEdit" as "begin-text-edit" => begin_text_edit::BeginTextEdit,
        "cancelTextEdit" as "cancel-text-edit" => cancel_text_edit::CancelTextEdit,
        "transformCanvas" as "transform-canvas" => transform_canvas::TransformCanvas,
        "importCube" as "import-cube" => import_cube::ImportCube,
        "importCubeFile" as "import-cube-file" => import_cube_file::ImportCubeFile,
        "editLayerStyle" as "layer-style" => edit_layer_style::EditLayerStyle,
        "toggleDropShadow" as "drop-shadow" => toggle_drop_shadow::ToggleDropShadow,
        "toggleOutline" as "outline" => toggle_outline::ToggleOutline,
        "copyLayerStyle" as "copy-layer-style" => copy_layer_style::CopyLayerStyle,
        "pasteLayerStyle" as "paste-layer-style" => paste_layer_style::PasteLayerStyle,
        "clearLayerStyle" as "clear-layer-style" => clear_layer_style::ClearLayerStyle,
        "strokeSelection" as "stroke-selection" => stroke_selection::StrokeSelection,
        "strokeShape" as "stroke-shape" => stroke_shape::StrokeShape,
        "selectOpaquePixels" as "select-opaque-pixels" => select_opaque_pixels::SelectOpaquePixels,
    }
}

// 🧷️ `app_commands!` addresses each payload module by a single identifier, so every `🎮️commands/*`
// payload module is imported here under its own flat name.
use crate::commands::{set_active_example, export_png, export_jpeg, set_paint_target, set_mask_value, set_fill_tolerance};
use crate::commands::{set_filter_kind, set_filter_parameter, paint_gradient, retouch_stroke, set_paint_tool};
use crate::commands::{add_shape_layer, add_text_layer, begin_text_edit, cancel_text_edit, commit_text_edit, edit_layer_content, rasterize_layer, set_shape_kind};
use crate::commands::set_image_grid;
use crate::commands::{select_pixels, set_selection_merge, set_selection_radius, recenter_composite};
use crate::commands::{mask_from_selection, flatten_layers, merge_down, paint_stroke, fill_region, apply_filter, transform_image, fill_selection, magic_erase};
use crate::commands::{add_layer, delete_layer, drop_layer_kind, duplicate_layer, move_layer, patch_layer, patch_layers, set_layer_visible, toggle_layer_visible};
use crate::commands::{set_brush_opacity, set_brush_size, set_brush_color, set_brush_hardness};
use crate::commands::camera::{set_camera, set_camera_zoom};
use crate::commands::set_composite_viewport;
use crate::commands::{decrease_brush_hardness, increase_brush_hardness, next_brush_preset, previous_brush_preset, reset_colors, zoom_in, zoom_out, zoom_to_actual_size, zoom_to_fit};
use crate::commands::{delete_selection, duplicate_selection, select_all_pixels, deselect_pixels, invert_pixel_selection, increase_brush_size, decrease_brush_size, swap_colors, set_secondary_color};
use crate::commands::layer_style::{clear_layer_style, copy_layer_style, edit_layer_style, paste_layer_style, toggle_drop_shadow, toggle_outline};
use crate::commands::{add_guide, clear_guides, move_guide, remove_guide, set_view_aid};
use crate::commands::import_cube;
use crate::commands::import_cube::file as import_cube_file;
use crate::commands::import_png;
use crate::commands::import_png::file as import_png_file;
use crate::commands::merge_layers;
use crate::commands::{export_bmp, export_tiff, export_gif, export_webp, export_svg, export_pdf, export_psd, export_json};
use crate::commands::{change_canvas_size, crop_canvas, nudge_layer, resize_image, set_size_option, transform_canvas, transform_layer, transform_selection};
use crate::commands::{stroke_selection, stroke_shape};
use crate::commands::select_opaque_pixels;
use crate::commands::arrange_layers::{group_layers, ungroup_layers, raise_layers, lower_layers, layers_to_top, layers_to_bottom, select_layer_above, select_layer_below, extend_layers_above, extend_layers_below};

//#endregion 🔖️Commands

