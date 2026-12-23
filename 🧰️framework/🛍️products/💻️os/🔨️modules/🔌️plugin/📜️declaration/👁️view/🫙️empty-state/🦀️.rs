//! 🫙️ The uninhabited config, draft, presence and transient lanes with their store owners and retirement, below the declaration views that re-export them.
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
use pack::snapshot::ArtifactPack;
use semio_framework_value::{ValueError, retained_clone::RetainedCloneProgress};
use semio_ui_locale::LocalizedLabel;

#[doc(hidden)]
#[path = "../../../👥️presence/♻️retirement/🦀️.rs"]
pub mod presence_retirement;
#[doc(hidden)]
#[path = "../../../🎚️config/🚫️none/♻️retirement/🦀️.rs"]
pub mod no_config_retirement;
#[doc(hidden)]
#[path = "../../../📝️draft/🚫️none/♻️retirement/🦀️.rs"]
pub mod no_draft_retirement;
#[doc(hidden)]
#[path = "../../../🫧️transient/♻️retirement/🦀️.rs"]
pub mod transient_retirement;

#[path = "../🕳️empty-lanes/🦀️.rs"]
mod empty_lanes;
pub use empty_lanes::{
    NoConfig, NoConfigMutation, NoConfigGenesisOwner, NoDraft, NoDraftMutation, NoDraftGenesisOwner, NoPresence, NoPresenceMutation,
    NoStateDiff, NoTransient, NoTransientMutation,
};
