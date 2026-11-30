//! 🧷️ Declared tool registration capture returns every original alias on each cancelled prefix.
#[cfg(test)]
pub(crate) use semio_plugin_instance_initialization::stores as original_instance_stores;
#[cfg(test)]
#[path = "../../../🌱️initialization/🧪️tests/🪟️native-window/🦀️.rs"]
pub(crate) mod fixture;
#[cfg(test)]
#[path = "../../📥️staging/🧱️components/🏛️declarations/🌱️capture/🧪️tests/🦀️.rs"]
mod capture;

#[cfg(test)]
#[path = "../../../../🌱️initialization/🌱️genesis/🧪️tests/🎟️admission/🦀️.rs"]
mod genesis_admission;

#[cfg(test)]
#[path = "typed-command.rs"]
mod typed_command;

#[cfg(test)]
#[path = "../../../../🌱️initialization/🌱️genesis/🧪️tests/📦️handoff/🦀️.rs"]
mod genesis_handoff;

#[cfg(test)]
pub(crate) use semio_framework_job::*;
#[cfg(test)]
pub(crate) use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
#[cfg(test)]
pub(crate) use semio_os_kernel as store;
#[cfg(test)]
pub(crate) use semio_os_kernel as protocol;
#[cfg(test)]
pub(crate) use std::mem::size_of;
#[cfg(test)]
pub(crate) const TURN:RetainedCloneGrant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:16<<20,maximum_release_bytes:1<<20,maximum_depth:4096};
#[cfg(test)]
pub(crate) fn caller()->OriginalJobFixtureCaller{let mut caller=OriginalJobFixtureCaller::admit(OperationId(78224),Generation(9),RetainedCloneGrant{maximum_items:1<<26,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<29,maximum_depth:4096},default_now_us,u64::MAX,1<<26);caller.retain_dispatch().unwrap();caller}

#[cfg(test)]
#[path = "../../../../👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs"]
mod original_emission_capture_tests;

#[cfg(test)]
#[path = "../../📥️staging/🧱️components/🏛️declarations/🧪️tests/🦀️.rs"]
mod declarations;
#[cfg(test)]
#[path = "../../../../🪟️window/🎚️config/🧭️owner-registry/🌱️registration/🧪️tests/🦀️.rs"]
mod window_registration;
#[cfg(test)]
#[path = "../../../../🪟️window-kits/📇️registry/🌱️original/🧪️tests/🦀️.rs"]
mod registry_census;
#[cfg(test)]
#[path = "../../../../📜️declaration/👁️view/🕳️empty-lanes/genesis-tests.rs"]
mod empty_lane_genesis;

#[cfg(test)]
#[path = "native-store.rs"]
pub(crate) mod native_store;
#[cfg(test)]
#[path = "../../../../👷️job/🏛️reserved/📌️checkpoint/🧪️tests/🦀️.rs"]
mod reserved_checkpoint;
#[cfg(test)]
#[path = "../../../../👷️job/🏛️reserved/🪆️child-vcs/🧪️tests/🦀️.rs"]
mod child_vcs;
#[cfg(test)]
#[path = "../../../../👷️job/🏛️reserved/🪆️child-vcs/📌️checkpoint/🧪️tests/🦀️.rs"]
mod child_vcs_checkpoint;
