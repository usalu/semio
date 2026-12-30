//! ↩️ text-inverse of `semio-s-artifact-puzzle-2d` — a path-preserving carve of the artifact root mounts.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;

pub use crate::standards::v1::subsets::any::schema::snapshot::Puzzle2dSnapshot;
pub use crate::standards::v1::subsets::any::schema::diff::Puzzle2dDiff;
pub use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;

#[path = "🪞️mirror/🦀️.rs"]
mod mirror;
pub use mirror::*;


#[cfg(test)]
mod tests {
    #[test]
    fn owned_json_factory_keeps_the_public_route() {
        let public = crate::standards::v1::subsets::any::io::owned::JSON_FACTORY;
        let owner = semio_s_artifact_puzzle_2d_owned_json::JSON_FACTORY;
        assert!(std::ptr::fn_addr_eq(public.demand, owner.demand));
        assert!(std::ptr::fn_addr_eq(public.admit, owner.admit));
    }
}
