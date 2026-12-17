//! 🛠️ Physical machine and member planning.

#[path = "../🧱️curing/🦀️.rs"]
pub mod curing;
#[path = "../📳️vibration/🦀️.rs"]
pub mod vibration;
#[path = "../✂️sheet-shear/🦀️.rs"]
pub mod shear;
#[path = "../🗜️press-brake/🦀️.rs"]
pub mod press_brake;
#[path = "../🪚️band-saw/🦀️.rs"]
pub mod band_saw;
#[path = "../🕳️annular-drilling/🦀️.rs"]
pub mod annular_drilling;
#[path = "../🔥️through-profile/🦀️.rs"]
pub mod through_profile;
#[path = "../🏗️assembly-members/🦀️.rs"]
pub mod assembly_members;
#[path = "../⚡️spot-weld-planning/🦀️.rs"]
pub mod spot_weld;
#[path = "../🔩️blind-rivet-planning/🦀️.rs"]
pub mod blind_rivet;
#[path = "../🛷️move-member/🦀️.rs"]
pub mod move_member;

pub use p3d_slot_boundaries::dado;
#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🪚️dado/🦀️.rs"]
mod dado_tests;

pub use p3d_slot_boundaries::plunge_groove;
pub use process3d_cut_plans::horizontal_band;
pub use process3d_cut_plans::chain_bar;
pub use process3d_cut_plans::table_rip;
pub use process3d_cut_plans::cold_saw;
use p3d_slot_boundaries::circular_boundary;

pub mod circular {
    pub use super::circular_boundary::circular_crosscut_remainders;
    pub use process3d_cut_plans::circular::{
        CircularPass, CircularPlan, CircularTool, circular_approach, plan_circular_crosscut,
    };
}
pub use p3d_slot_boundaries::biscuit_joiner;
pub use process3d_cut_plans::hollow_chisel_mortiser;
pub use process3d_cut_plans::rotary_hammer;
#[path = "🧱️rotary-hammer/🦀️.rs"]
pub mod rotary_hammer_boundary;
pub use process3d_cut_plans::cnc_router_slot;
pub use p3d_slot_boundaries::cnc_router_boundary;
pub use process3d_cut_plans::{wood_screw_gun,wood_nail_gun_contact};
pub use p3d_slot_boundaries::pillar_counterbore;
pub use process3d_cut_plans::angle_grinder;
pub use p3d_slot_boundaries::forstner_bore;
pub use process3d_cut_plans::diamond_power;
#[path = "🪵️orbital/🦀️.rs"]
pub mod orbital;
pub use p3d_slot_boundaries::planer;
pub use p3d_slot_boundaries::pocket_jig;
#[path = "📦️palletizer/🦀️.rs"]
pub mod palletizer;
pub use p3d_slot_boundaries::sliding_miter;
pub use p3d_slot_boundaries::wall_saw;
#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🪚️cold-saw/🦀️.rs"]
mod cold_saw_tests;
#[path = "💎️diamond-wire/🦀️.rs"]
pub mod diamond_wire;
#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🪚️plunge-groove/🦀️.rs"]
mod plunge_groove_tests;

pub use p3d_slot_boundaries::cut_shapes;
#[path = "🧱️wall-chaser/🦀️.rs"]
pub mod wall_chaser;
#[path = "🪚️recipe-adapters/🦀️.rs"]
pub mod recipe_adapters;

#[path = "🌫️curing-compound/🦀️.rs"]
pub mod curing_compound;

#[path = "🪚️floor-saw/🦀️.rs"]
pub mod floor_saw;
