//! 🔗️ EN 1998 tie beam mutation leaves: span, section, steel and relative displacement.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📍️change-tie-beam-displacement-limit/🦀️.rs"]
pub mod change_tie_beam_displacement_limit;
#[path = "../📍️change-tie-beam-relative-displacement/🦀️.rs"]
pub mod change_tie_beam_relative_displacement;
#[path = "../📍️change-tie-beam-steel-design-strength/🦀️.rs"]
pub mod change_tie_beam_steel_design_strength;
#[path = "../📍️change-tie-beam-steel-area/🦀️.rs"]
pub mod change_tie_beam_steel_area;
#[path = "../📍️change-tie-beam-depth/🦀️.rs"]
pub mod change_tie_beam_depth;
#[path = "../📍️change-tie-beam-width/🦀️.rs"]
pub mod change_tie_beam_width;
#[path = "../📍️change-tie-beam-span/🦀️.rs"]
pub mod change_tie_beam_span;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the tie beams mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum TieBeamsMutation {
    ChangeTieBeamDisplacementLimit(change_tie_beam_displacement_limit::ChangeTieBeamDisplacementLimit),
    ChangeTieBeamRelativeDisplacement(change_tie_beam_relative_displacement::ChangeTieBeamRelativeDisplacement),
    ChangeTieBeamSteelDesignStrength(change_tie_beam_steel_design_strength::ChangeTieBeamSteelDesignStrength),
    ChangeTieBeamSteelArea(change_tie_beam_steel_area::ChangeTieBeamSteelArea),
    ChangeTieBeamDepth(change_tie_beam_depth::ChangeTieBeamDepth),
    ChangeTieBeamWidth(change_tie_beam_width::ChangeTieBeamWidth),
    ChangeTieBeamSpan(change_tie_beam_span::ChangeTieBeamSpan),
}
