//! ⚖️ EN 1993 check laws: the compliance and special-wiring suites run against the public surface of the checks crate.

#![allow(async_fn_in_trait)]
#![cfg(test)]

pub use semio_s_artifact_norm_en1993_checks::*;

#[path = "../../../../🧪️tests/⚖️compliance/🦀️.rs"]
mod compliance_tests;

#[path = "../🔭️special-wiring/🦀️.rs"]
mod special_wiring_tests;

#[path = "../🚫️input-domain/🦀️.rs"]
mod input_domain_tests;

#[path = "../📏️input-bounds/🦀️.rs"]
mod input_bounds_tests;

#[path = "../🔕️zero-notes/🦀️.rs"]
mod zero_notes_tests;

#[path = "../🔥️stainless-fire/🦀️.rs"]
mod stainless_fire_tests;

#[path = "../🌡️temperature-rows/🦀️.rs"]
mod temperature_rows_tests;

#[path = "../🏷️choice-names/🦀️.rs"]
mod choice_names_tests;

#[path = "../🔢️decimal-signs/🦀️.rs"]
mod decimal_signs_tests;

#[path = "../🧩️stand-ins/🦀️.rs"]
mod stand_ins_tests;

#[path = "../🕸️frame-mechanism/🦀️.rs"]
mod frame_mechanism_tests;

#[path = "../🔖️registry-rows/🦀️.rs"]
mod registry_rows_tests;

#[path = "../🕵️undeclared-reads/🦀️.rs"]
mod undeclared_reads_tests;

#[path = "../🌀️mcr-solver/🦀️.rs"]
mod mcr_solver_tests;

#[path = "../🧯️senseless-values/🦀️.rs"]
mod senseless_values_tests;

#[path = "../🛟️unsafe-side/🦀️.rs"]
mod unsafe_side_tests;
