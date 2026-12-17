//! 📏️ The volume facts the collector decides on: the size of the cache volume and the bytes it leaves free.
//! @see ../🧬️schema/🔣️.json

use serde::{Deserialize, Serialize};

/// 📏️ The volume facts the collector decides on: the budget is the volume, the free bytes what the budget leaves.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Facts { pub volume_bytes: u64, pub free_bytes: u64 }
