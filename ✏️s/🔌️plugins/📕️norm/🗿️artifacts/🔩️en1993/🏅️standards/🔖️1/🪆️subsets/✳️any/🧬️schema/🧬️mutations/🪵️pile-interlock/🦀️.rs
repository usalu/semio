//! 🪵️ EN 1993 pile mutation leaves: interlock bending factor, interlock stiffness factor, section modulus and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🪵️change-pile-ilock-bending-factor/🦀️.rs"]
pub mod change_pile_ilock_bending_factor;
#[path = "../🪵️change-pile-interlock-stiff-factor/🦀️.rs"]
pub mod change_pile_interlock_stiff_factor;
#[path = "../🪵️change-pile-section-modulus/🦀️.rs"]
pub mod change_pile_section_modulus;
#[path = "../🪵️change-pile-shear-area/🦀️.rs"]
pub mod change_pile_shear_area;
#[path = "../🪵️change-pile-design-moment/🦀️.rs"]
pub mod change_pile_design_moment;
#[path = "../🪵️change-pile-design-shear/🦀️.rs"]
pub mod change_pile_design_shear;
#[path = "../🪵️change-pile-interlock-shear/🦀️.rs"]
pub mod change_pile_interlock_shear;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪵️pile-interlock` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PileInterlockMutation {
    ChangePileIlockBendingFactor(change_pile_ilock_bending_factor::ChangePileIlockBendingFactor),
    ChangePileInterlockStiffFactor(change_pile_interlock_stiff_factor::ChangePileInterlockStiffFactor),
    ChangePileSectionModulus(change_pile_section_modulus::ChangePileSectionModulus),
    ChangePileShearArea(change_pile_shear_area::ChangePileShearArea),
    ChangePileDesignMoment(change_pile_design_moment::ChangePileDesignMoment),
    ChangePileDesignShear(change_pile_design_shear::ChangePileDesignShear),
    ChangePileInterlockShear(change_pile_interlock_shear::ChangePileInterlockShear),
}
//#endregion 🔖️Group
