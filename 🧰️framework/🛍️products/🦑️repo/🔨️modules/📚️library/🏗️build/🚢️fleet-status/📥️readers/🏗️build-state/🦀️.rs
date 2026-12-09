//! 🏗️ The readers of the fleet status that report the state of the build machinery on disk: the bazel servers, the generations of the graph, the offload counters, the compile health and the storage and cache of the build.
//!
//! @see ../🦀️.rs the readers and their runner

#![cfg_attr(windows, feature(windows_by_handle))]

use context::Context;

#[path = "../🏗️bazel/🦀️.rs"]
pub mod bazel;
#[path = "../🕰️generation/🦀️.rs"]
pub mod generation;
#[path = "../🏥️health/🦀️.rs"]
pub mod health;
#[path = "../🚀️offload/🦀️.rs"]
pub mod offload;
#[path = "../💾️storage/🦀️.rs"]
pub mod storage;
#[path = "../🗄️cas/🦀️.rs"]
pub mod cas;
