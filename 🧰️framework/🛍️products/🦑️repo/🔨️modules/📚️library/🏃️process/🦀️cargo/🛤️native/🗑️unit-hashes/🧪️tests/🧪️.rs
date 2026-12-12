//! 🧪 Entry of the stale unit hash laws: the public planner, ledger, reclaim and lease surface judged against the JSON vectors.
#![allow(unused_imports)]
pub use semio_framework_repo_cargo_unit_hashes::*;
use semio_framework_repo_cargo_lanes as lanes;
use semio_framework_repo_cargo_unit_hashes_policy::{area, number, policy, say, size, stage_name, word, words};
use semio_framework_repo_cargo_unit_hashes_headroom as headroom;
use semio_framework_repo_cargo_unit_hashes_kick as kick;
use semio_framework_repo_cargo_unit_hashes_relief as relief;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;
#[path = "🦀️.rs"]
mod tests;
