//! 📐️ Remodeling play app commands — real size, ground, origin and region. The commands that only change the document are
//! handled here, one undoable edit each; the picking commands keep their state in the editor and are applied there.

use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::align_edits::{automatic_ground_placement, camera_centres, ground_points, proposed_region_box, region_from_world, region_points, typed_placement, typed_region};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{Placement, RegionBox, RemodelingSnapshot};
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_placement::update_placement;
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_region::update_region;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_framework_value_derive::{FromValue, ToValue};

type Outcome = Result<Emit<RemodelingMutation, NoConfigMutation>, Fault>;

/// 🚫️ A refusal of an alignment or region command.
pub fn refused(code: &'static str, message: &str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.to_string())
}

/// 📍️ One edit of the placement.
pub fn placed(placement: Placement) -> Emit<RemodelingMutation, NoConfigMutation> {
    Emit::mutations(vec![update_placement(placement)])
}

/// 🔲️ One edit of the region.
pub fn limited(region: Option<RegionBox>) -> Emit<RemodelingMutation, NoConfigMutation> {
    Emit::mutations(vec![update_region(region)])
}

/// 🔢️ A typed number.
fn number(value: &str) -> Result<f64, Fault> {
    value.trim().replace(',', ".").parse().map_err(|_| refused("remodeling.align.number", "this is not a number"))
}

macro_rules! command {
    ($(#[$doc:meta])* $module:ident, $name:ident, $keyword:tt, { $($field:ident: $kind:tt),* }) => {
        $(#[$doc])*
        pub mod $module {
            use super::*;

            #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $keyword)]
            pub struct $name { $(pub $field: $kind),* }

            pub fn handle(payload: &$name, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Outcome {
                super::$module(payload, doc.snapshot)
            }
        }
    };
}

command!(/** 🎯️ `align-tool`. */ align_tool, AlignTool, "align-tool", { tool: String });
command!(/** 👆️ `align-pick`. */ align_pick, AlignPick, "world-tool-pick", { id: String, x: f64, y: f64, z: f64 });
command!(/** 📏️ `align-scale`. */ align_scale, AlignScale, "align-scale", { distance: String });
command!(/** 📏️ `align-unit`. */ align_unit, AlignUnit, "align-unit", { unit: String });
command!(/** 🪄️ `align-ground`. */ align_ground, AlignGround, "align-ground", {});
command!(/** ♻️ `reset-placement`. */ reset_placement, ResetPlacement, "reset-placement", {});
command!(/** ⌨️ `set-placement`. */ set_placement, SetPlacement, "set-placement", { field: String, value: String });
command!(/** ✨️ `propose-region`. */ propose_region, ProposeRegion, "propose-region", {});
command!(/** 🧹️ `clear-region`. */ clear_region, ClearRegion, "clear-region", {});
command!(/** ⌨️ `set-region`. */ set_region, SetRegion, "set-region", { field: String, value: String });
command!(/** ✋️ `relocate-region`: the pose the box handles were left in, in the world. */ relocate_region, RelocateRegion, "relocate-target-volume", { px: f64, py: f64, pz: f64, qx: f64, qy: f64, qz: f64, qw: f64, sx: f64, sy: f64, sz: f64 });

fn align_tool(_: &align_tool::AlignTool, _: &RemodelingSnapshot) -> Outcome {
    Ok(Emit::default())
}

fn align_pick(_: &align_pick::AlignPick, _: &RemodelingSnapshot) -> Outcome {
    Ok(Emit::default())
}

fn align_scale(_: &align_scale::AlignScale, _: &RemodelingSnapshot) -> Outcome {
    Ok(Emit::default())
}

fn align_unit(_: &align_unit::AlignUnit, _: &RemodelingSnapshot) -> Outcome {
    Ok(Emit::default())
}

fn align_ground(_: &align_ground::AlignGround, scene: &RemodelingSnapshot) -> Outcome {
    automatic_ground_placement(&scene.placement, &ground_points(scene), &camera_centres(scene))
        .map(placed)
        .ok_or_else(|| refused("remodeling.align.no-ground", "no dominant ground plane was found; pick three ground points instead"))
}

fn reset_placement(_: &reset_placement::ResetPlacement, _: &RemodelingSnapshot) -> Outcome {
    Ok(placed(Placement::default()))
}

fn set_placement(payload: &set_placement::SetPlacement, scene: &RemodelingSnapshot) -> Outcome {
    typed_placement(&scene.placement, &payload.field, number(&payload.value)?).map(placed).ok_or_else(|| refused("remodeling.align.value", "this value is not allowed here"))
}

fn proposed(scene: &RemodelingSnapshot) -> Result<RegionBox, Fault> {
    proposed_region_box(&scene.placement, &region_points(scene)).ok_or_else(|| refused("remodeling.align.no-cloud", "a region needs a mesh or a sparse cloud; reconstruct or import a model first"))
}

fn propose_region(_: &propose_region::ProposeRegion, scene: &RemodelingSnapshot) -> Outcome {
    Ok(limited(Some(proposed(scene)?)))
}

fn clear_region(_: &clear_region::ClearRegion, _: &RemodelingSnapshot) -> Outcome {
    Ok(limited(None))
}

fn set_region(payload: &set_region::SetRegion, scene: &RemodelingSnapshot) -> Outcome {
    let value = number(&payload.value)?;
    let region = match &scene.region {
        Some(region) => region.clone(),
        None => proposed(scene).or_else(|_| region_from_world(&scene.placement, [0.0; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3]).ok_or_else(|| refused("remodeling.align.value", "this value is not allowed here")))?,
    };
    typed_region(&scene.placement, &region, &payload.field, value).map(|region| limited(Some(region))).ok_or_else(|| refused("remodeling.align.value", "this value is not allowed here"))
}

fn relocate_region(payload: &relocate_region::RelocateRegion, scene: &RemodelingSnapshot) -> Outcome {
    region_from_world(&scene.placement, [payload.px, payload.py, payload.pz], [payload.qx, payload.qy, payload.qz, payload.qw], [payload.sx, payload.sy, payload.sz])
        .map(|region| limited(Some(region)))
        .ok_or_else(|| refused("remodeling.align.value", "the region needs a volume"))
}
