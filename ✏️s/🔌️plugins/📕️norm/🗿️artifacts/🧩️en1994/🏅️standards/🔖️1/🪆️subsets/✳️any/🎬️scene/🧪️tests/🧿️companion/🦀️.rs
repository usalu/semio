//! 🧿️ Companion tests of the EN 1994 scene: laws and golden per member kind, live-scene equivalence and design-case projection.
//!
//! 🧭️ The tests are mounted unchanged from the production tree and reach the production crate through its public API only.
#![cfg(test)]

pub use semio_s_artifact_norm_en1994_scene::*;

extern crate semio_s_artifact_norm_en1994_checks as checks;
extern crate semio_s_artifact_norm_en1994_model as model;
extern crate semio_s_plugin_norm_compliance as norm;
extern crate semio_s_plugin_norm_mechanics as mechanics;
extern crate semio_s_plugin_norm_structural_scene as scene;
extern crate semio_s_artifact_norm_en1994_scene_base as base;

use base::{kit, statics};
use model::En1994Snapshot;
use norm::CheckReport;
use scene::projection::{project_whole, Fragment, Kit, KitDoc, Part, ProjectionContext, SceneKit};
use scene::projection_kit;
use scene::tessellation::Lod;
use scene::{live_scene, EntityRef, LocalizedCopy, SceneRevision, StructuralScene};
use std::collections::BTreeMap;

#[path = "../🔬️unit/🦀️.rs"]
mod unit;

#[path = "../🔬️live/🦀️.rs"]
mod live_law;

#[path = "../🗂️cases/🦀️.rs"]
mod cases_tests;

#[path = "../🌍️web-page/🦀️.rs"]
mod web_page;
