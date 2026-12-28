//! 🗺️ GIS 2D play app — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum and
//! the manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, the map canvas
//! and its chrome in `🎭️modes/✏️edit/🪟️windows/🗺️map` (+ its `🎚️options/*`), panel trees in
//! `📌️panels/*`, labels in `🦀️terminology.rs`, view state in `🦀️config.rs`, the shared `MapHost`
//! projection in `🦀️maphost.rs`, and document-side compute in `crate::schema`.
//! This app's typed media I/O surface (`gis2d_io`/ports/`gis2d_map_media`) lives below in `🔖️Io` —
//! relocated from the artifact's `⚙️engine` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES),
//! since an `AppIo` surface is app behaviour, not artifact data.

use crate::editor::gis2d::commands::{attributes, example, features, inference, shell, transfer, view};
use crate::editor::gis2d::modes::edit::windows::map::config::{self as map_config, layer_visible, mutations as map_config_mutations, MapWindowConfig, MapWindowConfigMutation};
use crate::editor::gis2d::modes::edit;
use crate::editor::gis2d::modes::edit::windows::map;
use crate::editor::gis2d::panels::{artifact as document_panel, catalogue as catalogue_panel, inspection as inspection_panel, table as table_panel};
use crate::editor::gis2d::maphost::framed_camera;
use attributes::table::TableView;
use attributes::{colour_by_attribute, colour_emit, matches, quick_colourings, quick_selections, reset_emit, reset_selection_style, select_by_attribute, selected_vertices, set_table_view};
use crate::editor::gis2d::terminology::gis2d_labels;
use crate::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use crate::standards::v1::subsets::any::io::text::snapshot::{gis_map_document_from_descriptor_json};
use crate::{GisMapSnapshot, MapFeature, GIS_MAP_SCHEMA};
use crate::standards::v1::subsets::any::artifact_declaration::{artifact_kind};
use crate::tile_coordinates::gis_policy::GIS_MAP_LAYER_KEYS;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
use semio_plugin::app::InteractionView;
use semio_plugin::retained_command::{ArtifactCommandWork, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::tree_item;
use semio_plugin::tree_item_with_action;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionDescriptor;
use semio_plugin::ActionKind;
use semio_plugin::AppIo;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::Menu;
use semio_plugin::MergeMode;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::WindowMeasure;
use semio_plugin::INTERACTION_SELECT_ACTION_ID;
use serde_json::Value;
use std::collections::HashMap;
use pack::snapshot::ArtifactPack;
use semio_framework_2d_compute::EngineHandles;

pub use semio_s_artifact_gis_gismap_inferences::editor::gis2d::constants_and_io;
pub use constants_and_io::*;

#[path = "🕹️commands-and-retained-jobs/🦀️.rs"]
mod commands_and_retained_jobs;
pub use commands_and_retained_jobs::*;

pub use semio_s_artifact_gis_gismap_gis2d_features::geometry;

#[path = "📬️one-item-preparation/🦀️.rs"]
mod one_item_preparation;
pub use one_item_preparation::*;

#[path = "🧭️play-app-editor/🦀️.rs"]
mod play_app_editor;
use play_app_editor::*;

#[path = "🧾️manifest/🦀️.rs"]
mod manifest;
pub use manifest::*;

//#region 🔖️Commands

// 🧷️ `app_commands!` addresses each payload module by a single identifier.
use example::set_active_example;
use features::{add_feature, add_feature_property, join_routes, join_selected_routes, remove_feature_property, split_route, delete_feature, delete_features, delete_selection, draw_feature, duplicate_features, duplicate_selection, edit_vertex, move_feature, patch_positions, patch_route, patch_routes, rename_feature, set_feature_property, set_feature_style};
use features::geometry_operations::{buffer_selection, simplify_selection, hull_selection, centroid_selection, unite_selection, intersect_selection, subtract_selection};
use inference::propose_bounds_region;
use transfer::{export_map_file, import_map_file, import_map_file_content};
use shell::open_source;
use view::{fit_selection, fit_world, focus_feature, go_to, set_camera, set_layer_stroke_scale, set_lod_mode, set_render_mode, set_vector_style, toggle_layer_visibility, toggle_snapping, move_layer};
//#endregion 🔖️Commands

