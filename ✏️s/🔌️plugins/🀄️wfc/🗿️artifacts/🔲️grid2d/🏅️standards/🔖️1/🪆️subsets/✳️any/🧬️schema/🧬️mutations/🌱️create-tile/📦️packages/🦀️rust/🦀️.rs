//! 🌱️ create-tile of `semio-s-artifact-wfc-grid2d` — a path-preserving carve of the artifact root mounts.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

#[cfg(test)]
pub use crate::standards::v1::subsets::any::schema::snapshot::Grid2dSnapshot;
pub mod diff {
    pub use crate::standards::v1::subsets::any::schema::diff::*;
}
pub mod schema {
    pub use super::standards::v1::subsets::any::schema::*;
}

#[path = "🪞️mirror/🦀️.rs"]
mod mirror;
pub use mirror::*;

#[cfg(test)]
#[test]
fn rule_types_share_the_existing_owner() {
    use crate::standards::v1::subsets::any::schema::mutations as local;
    use semio_s_artifact_wfc_grid2d_rule_mutations::standards::v1::subsets::any::schema::mutations as owner;
    let _: fn(owner::change_rule::ChangeRule) -> local::change_rule::ChangeRule = |value| value;
    let _: fn(owner::create_rule::CreateRule) -> local::create_rule::CreateRule = |value| value;
    let _: fn(owner::delete_rule::DeleteRule) -> local::delete_rule::DeleteRule = |value| value;
}
