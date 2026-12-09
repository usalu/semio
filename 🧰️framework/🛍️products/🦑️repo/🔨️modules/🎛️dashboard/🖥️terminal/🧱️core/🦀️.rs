//! 🧱️ The dashboard terminal core: the dashboard state with its windows, panes, daemon sessions, fleet and control plane, which the controls and the composition build on.
//!
//! @see ../⌨️controls/🦀️.rs

use dashboard_launcher as launcher;

#[path = "../🪟️windows/🦀️.rs"]
pub mod windows;
#[path = "../📋️panes/🦀️.rs"]
pub mod panes;
#[path = "../📡️sessions/🦀️.rs"]
pub mod sessions;
#[path = "../📊️fleet/🦀️.rs"]
pub mod fleet;
#[path = "../🗂️plane/🦀️.rs"]
pub mod plane;
#[path = "../📂️sources/🦀️.rs"]
pub mod sources;
