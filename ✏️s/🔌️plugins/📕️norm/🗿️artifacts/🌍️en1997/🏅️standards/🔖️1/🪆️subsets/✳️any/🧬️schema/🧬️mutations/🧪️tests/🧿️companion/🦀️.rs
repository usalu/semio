//! 🧿️ Companion tests of the EN 1997 mutation dispatch: per-variant semantics, round trips and the kind catalogue.
//!
//! 🧭️ The tests are mounted unchanged from the production tree and reach the production crate through its public API only.
#![cfg(test)]

pub use semio_s_artifact_norm_en1997_mutations::*;

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[path = "../🔬️kinds-catalog/🦀️.rs"]
mod kinds_catalog;

#[path = "../🔬️unit/🦀️.rs"]
mod tests;
