//! 🧼️ Workspace cleaner: misplaced emoji mounts, closed-ticket generated output, oversized artifacts, empty and marker-only folders, and rustc incremental caches.
//!
//! Domain logic of `repo clean`; every external program sits behind [`tools::Tools`].
//!
//! @see ../../.agents/skills/clean/SKILL.md
//! @see ./🧪️tests/🦀️.rs

#[path = "🔌️tools/🦀️.rs"]
pub mod tools;
#[path = "🛡️protection/🦀️.rs"]
pub mod protection;
#[path = "🏠️local-outputs/🦀️.rs"]
pub mod local_outputs;
#[path = "🔍️candidate-discovery/🦀️.rs"]
pub mod discovery;
#[path = "🔍️empty-folders/🦀️.rs"]
pub mod empty_folders;
#[path = "🔍️marker-only-folders/🦀️.rs"]
pub mod marker_only_folders;
#[path = "🗑️removal/🦀️.rs"]
pub mod removal;
#[path = "🎮️command/🦀️.rs"]
pub mod command;

pub use command::{parse_entry, run, Entry, Mode, Outcome};
pub use protection::{Kind, Removal};
pub use tools::{Control, Stop, SystemTools, Tools};
