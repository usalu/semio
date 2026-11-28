//! 🛢️ EN 1993 silo shell mutation leaves: meridional stress, hoop stress, shell shear stress and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🛢️change-silo-meridional-stress/🦀️.rs"]
pub mod change_silo_meridional_stress;
#[path = "../🛢️change-silo-hoop-stress/🦀️.rs"]
pub mod change_silo_hoop_stress;
#[path = "../🛢️change-silo-shell-shear-stress/🦀️.rs"]
pub mod change_silo_shell_shear_stress;
#[path = "../🛢️change-silo-boundary-factor-axial/🦀️.rs"]
pub mod change_silo_boundary_factor_axial;
#[path = "../🛢️change-silo-boundary-factor-hoop/🦀️.rs"]
pub mod change_silo_boundary_factor_hoop;
#[path = "../🛢️change-silo-boundary-factor-shear/🦀️.rs"]
pub mod change_silo_boundary_factor_shear;
#[path = "../🛢️change-silo-wall-friction/🦀️.rs"]
pub mod change_silo_wall_friction;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🛢️silo-meridional` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum SiloMeridionalMutation {
    ChangeSiloMeridionalStress(change_silo_meridional_stress::ChangeSiloMeridionalStress),
    ChangeSiloHoopStress(change_silo_hoop_stress::ChangeSiloHoopStress),
    ChangeSiloShellShearStress(change_silo_shell_shear_stress::ChangeSiloShellShearStress),
    ChangeSiloBoundaryFactorAxial(change_silo_boundary_factor_axial::ChangeSiloBoundaryFactorAxial),
    ChangeSiloBoundaryFactorHoop(change_silo_boundary_factor_hoop::ChangeSiloBoundaryFactorHoop),
    ChangeSiloBoundaryFactorShear(change_silo_boundary_factor_shear::ChangeSiloBoundaryFactorShear),
    ChangeSiloWallFriction(change_silo_wall_friction::ChangeSiloWallFriction),
}
//#endregion 🔖️Group
