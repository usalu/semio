//! 🖼️ Layout app engine — display-list construction, glyph layout, scene painting, hit-testing and
//! export (SVG/PDF/PNG/zip). Sibling topic file of `🦀️.rs` (headless compute is split across the
//! two purely because of size — see the master template's "+ sibling topic file for big engines" note).
//!
//! Relocated wholesale from the deleted artifact-tree `⚙️engine/🎬️scene` (ticket
//! 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES): `LayoutEngine` owns `&mut self` rendering
//! state (font/layout contexts) threaded through canvas, pointer, wasm and window-render call sites
//! across this app — the textbook D5 Behavioral case, and one of the two `*Engine` structs in this
//! ticket that IS constructed outside its own file (see the region → destination map's exception
//! clause). `parse_layout_document`/`resolve_page` (pure, artifact-level) stayed at `🧬️schema`;
//! `export_scene`/`rect_path_segments`/`LayoutError` (io/codec-dispatch territory) stayed
//! at `🚪️io` — this file reaches both by qualified path, which is the normal app→artifact direction.

use semio_s_artifact_layout_layout_model::LayoutError;
use semio_s_artifact_layout_layout_model::resolve_page;
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire2_codec::parse_layout_document;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds, LayoutRect, Page, ParagraphStyle, TextStory};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_framework_io_ports::{VectorNode, VectorScene, VectorSegment, VectorStyle};
use semio_framework_canvas::camera::{self, Camera, Viewport};
use semio_framework_canvas::{Affine, BezPath, Color, FillRule, Line, Point, Rect, RoundedRect, RoundedRectRadii, Scene, Stroke, Vec2};
use std::sync::OnceLock;
use ui_render::{FontDependencyId, FontFamilyChoice, ShapedText, TextAlignment, TextFontError, TextFontRole, TextFontSet, TextRunStyle, TextStyle, TextSystem};
#[cfg(not(target_arch = "wasm32"))]
use ui_render::{TextFontFiles, TextFontReadError};

#[path = "🎨️display-list-and-hit-testing/🦀️.rs"]
pub mod display_list_and_hit_testing;
use display_list_and_hit_testing::{DisplayColor, DisplayGlyph, DisplayGuide, DisplayImage, DisplayList, DisplayStroke, DisplayTextRun, StackPiece, bounds_to_display_rect, hit_test_page_frames, page_guide_at, stack_pieces};

pub use semio_s_artifact_layout_layout_text_engine::text_fonts;
use text_fonts::{LAYOUT_SANS, TEXT_FONTS, TextFontsInstallError};
#[cfg(not(target_arch = "wasm32"))]
use text_fonts::install_native_text_fonts;

#[path = "⚙️layout-engine-and-views/🦀️.rs"]
pub mod layout_engine_and_views;
use layout_engine_and_views::{LayoutEngine, build_display_list_for_page, default_paragraph, layout_story_in_frame, outside_interactive_view};

#[path = "🖌️drawing-strokes-and-paths/🦀️.rs"]
mod drawing_strokes_and_paths;
pub use drawing_strokes_and_paths::{drawing_kind, link_references_document_drawing};
use drawing_strokes_and_paths::paint_display_stroke;

#[path = "🧩️assemble-display-list/🦀️.rs"]
mod display_list_assembly;
use display_list_assembly::assemble_display_list;

#[path = "🔠️style-spans-and-preview-marks/🦀️.rs"]
mod style_spans_and_preview_marks;
pub use style_spans_and_preview_marks::preview_mark;
use style_spans_and_preview_marks::{color_from, paint_preview_mark, placed_kind_glyphs, story_run_glyphs, style_spans};

#[path = "🎬️scene-painting-and-queries/🦀️.rs"]
pub mod scene_painting_and_queries;



//#region 🧪️Tests

//#endregion 🧪️Tests



pub use semio_s_artifact_layout_layout_text_engine::paragraph;
pub use semio_s_artifact_layout_layout_text_engine::text_flow;

#[path = "🃏️cards/🦀️.rs"]
pub mod cards;
use cards::DisplayCard;

#[path="🧵️drawing/🦀️.rs"]
pub mod drawing_planning;

pub use semio_s_artifact_layout_layout_text_engine::metadata_index;

#[path = "🖼️canvas-layers/🦀️.rs"]
pub mod canvas_layers;

#[cfg(test)]
#[path = "🧪️tests/⚡️canvas/🦀️.rs"]
mod canvas_laws;

#[path = "🔎️thumbnails/🦀️.rs"]
pub mod thumbnails;
