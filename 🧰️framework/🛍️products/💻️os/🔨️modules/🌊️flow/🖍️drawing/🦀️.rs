//! 🖍️ Flow 2D drawing kernel — ephemeral node-evaluation scene-graph kernel (content-addressed via
//! the OS `EngineCache`) plus
//! its JSON bridge for the flow `draw` operator extension.
//!
//! 🪦 Relocated verbatim from the framework's `🧰️framework/🔨️modules/◻️2d/🗄️store/🦀️.rs`
//! (ticket 26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS) — that file was a
//! **parallel non-artifact store** living in shared framework surface, duplicating what should be
//! (and, for the persisted drawing document, now is) `✳️drawing`'s real `ArtifactStore` + 17
//! mutation triads + `🎛flattened-scene` inference. This kernel is NOT that persisted document: it
//! is flow's own ephemeral, per-evaluation scratch geometry (shapes/booleans/gradients/text/trace/
//! DWG round-trip built and discarded while a node graph runs). It lives here, private to flow, rather than as shared framework API: nothing outside
//! flow's own two files (`💻️os/🔨️modules/🌊️flow/🖍️drawing/🦀️.rs`, this file, and
//! `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🦀️.rs`) ever referenced it. `PathSegment`/
//! `Vec2`/`DrawingError` remain shared framework surface
//! (`semio_framework_2d::{...}`) — genuinely generic geometry-kernel primitives also used by the
//! framework's own `booleans`/`trace` pure-function kernels and by the unrelated `🖍️draw` plugin.

use neural_engine as neural;

use std::collections::HashSet;
use std::fmt;
use std::sync::{LazyLock, Mutex};

use neural::EvalError;
use serde::{Deserialize, Serialize};
use semio_framework_value_derive::{FromValue, ToValue};

#[path = "🧭️kernel-types-and-path-segments/🦀️.rs"]
mod kernel_types_and_path_segments;
pub use kernel_types_and_path_segments::{
    Affine2D, DrawingFontFamily, DrawingHandle, DrawingKind, DrawingNode, DrawingScene, FillRule, FillStyle, GradientStop,
    LineCap, LineJoin, SceneNode, StrokeStyle,
};
use kernel_types_and_path_segments::{optional_path_segments, PathSegmentJson};

#[path = "🧰️kernel-trait-and-engine/🦀️.rs"]
mod kernel_trait_and_engine;
pub use kernel_trait_and_engine::{DrawingEngine, DrawingKernel};
use kernel_trait_and_engine::{
    drawing_handle_from_key, map_engine_fault, StoredNode,
    ENGINE_CACHE_BUDGET_BYTES,
};

#[cfg(test)]
#[path = "🔐️scene-read/🗄️table/🦀️.rs"]
mod scene_table;

#[cfg(test)]
#[path = "🔣️rectangle-pack/🦀️.rs"]
mod rectangle_pack;

#[path = "📐️affine-path-geometry/🦀️.rs"]
mod affine_path_geometry;

#[path = "🗄️store-and-geometry/🦀️.rs"]
mod store_and_geometry;
pub use store_and_geometry::{decode_rectangle_projection, encode_rectangle_projection, DrawingPackRead, DrawingReadState, DrawingReadStep, DrawingTextRead, DrawingTextSource, DrawingTextDecimal, DrawingTextTransfer, DrawingTextTransferOutput, TextSceneView, DrawingStore, RectangleStroke, RectangleView, StrokeDash, RECTANGLE_PROJECTION_MAX_BYTES, STROKE_DASH_CAPACITY};
use store_and_geometry::{polyline_segments, rect_segments};

#[path = "🧾️svg-and-pdf-export/🦀️.rs"]
mod svg_and_pdf_export;
use svg_and_pdf_export::{serialize_pdf, serialize_svg};

#[path = "🧱️kernel-impl/🦀️.rs"]
mod kernel_impl;

#[path = "🚨️refusal/🦀️.rs"]
mod refusal;
pub use refusal::{DrawingLanguage, DrawingRefusal, MAX_DRAWING_COORDINATE};

#[path = "🔀️boolean/🦀️.rs"]
mod boolean;
pub use boolean::{DrawingBoolean, DrawingBooleanProgress};

#[path = "📨️scene-pages/🦀️.rs"]
mod scene_pages;
pub use scene_pages::{answer_drawing_scene_read, await_drawing_export, drawing_scene_answer_of, drawing_scene_deadline, expire_drawing_scene_read, take_drawing_exports, DRAWING_SCENE_NO_ANSWER, DRAWING_SCENE_PAGE_DEADLINE_MS, DRAWING_SCENE_PAGE_RETRIES, accept_drawing_scene_page, begin_drawing_scene_read, drawing_scene_json, drawing_scene_page, drawing_scene_page_of, drawing_scene_read, drawing_scene_request_json, follow_drawing_scene_page, next_drawing_scene_request, read_owned_drawing_scenes, retry_refused_drawing_scenes, evaluated_drawing_handles, forget_drawing_scene_read, refuse_drawing_scene, DrawingScenePage, DrawingSceneRead, DRAWING_SCENE_CACHE_BYTES, DRAWING_SCENE_MAXIMUM_BYTES, DRAWING_SCENE_PAGE_BYTES};

#[path = "🌉️json-bridge/🦀️.rs"]
mod json_bridge;
use json_bridge::owner_scene as claim_free_scene;
pub use json_bridge::{
    boolean_segments_json, dispose_drawing, drawing_node_segments_json, export_pdf_json, export_svg_json, render_scene_json,
    retain_drawing_handles, begin_drawing_claim, claim_drawing_handles, with_drawing_kernel, drawing_pack_quote, drawing_pack_step, drawing_text_quote, drawing_text_step, drawing_text_take,
};

// #region 🔖️Engine
use semio_framework_2d_compute::Engine as _;

// #endregion 🔖️Engine

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️drawing-kernel/🦀️.rs"]
mod drawing_kernel_tests;
#[cfg(test)]
#[path = "🧪️tests/🔬️scene-style/🦀️.rs"]
mod scene_style_tests;
#[cfg(test)]
#[path = "🧪️tests/🔬️path-segment-json/🦀️.rs"]
mod path_segment_json_tests;
#[cfg(test)]
#[path = "🧪️tests/🔬️geometry/🦀️.rs"]
mod geometry_tests;
// #endregion 🔖️Tests
