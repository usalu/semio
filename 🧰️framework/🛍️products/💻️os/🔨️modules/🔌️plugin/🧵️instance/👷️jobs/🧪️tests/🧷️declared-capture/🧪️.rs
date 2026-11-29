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
#[path = "../../../../🌱️initialization/🌱️genesis/🧪️tests/📦️handoff/🦀️.rs"]
mod genesis_handoff;

#[cfg(test)]
use semio_framework_job::{close_original_retained_step, Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller, OriginalTurnFailure, StepContext};
#[cfg(test)]
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand};

#[cfg(test)]
const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 4096 };

#[cfg(test)]
fn caller() -> OriginalJobFixtureCaller {
    let mut caller = OriginalJobFixtureCaller::admit(
        OperationId(78223),
        Generation(9),
        RetainedCloneGrant { maximum_items: 1 << 26, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 29, maximum_depth: 4096 },
        semio_framework_job::default_now_us,
        u64::MAX,
        1 << 26,
    );
    caller.retain_dispatch().unwrap();
    caller
}

#[cfg(test)]
#[path = "../../../../👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs"]
mod original_emission_capture_tests;

#[cfg(test)]
#[path = "../../📥️staging/🧱️components/🏛️declarations/🧪️tests/🦀️.rs"]
mod declarations;

#[cfg(test)]
#[path = "../../../../📜️declaration/👁️view/🕳️empty-lanes/genesis-tests.rs"]
mod empty_lanes_genesis;

#[cfg(test)]
#[path = "../../../../🎮️command/🎟️typed/🧪️tests/🦀️.rs"]
mod original_typed_command_source_tests;

#[cfg(test)]
#[path = "../../../../🎮️command/🎟️typed/🎟️proof/🧪️tests/🦀️.rs"]
mod original_typed_command_qualification_tests;

#[cfg(test)]
#[path = "../../../../🎮️command/🎟️typed/📨️wire/🧪️tests/🦀️.rs"]
mod original_typed_command_wire_tests;

#[cfg(test)]
#[path = "../../../../🪟️window-kits/📇️registry/🌱️original/🧪️tests/🦀️.rs"]
mod window_kits_original_registry_tests;

#[cfg(test)]
#[path = "../../../../🪟️window/🎚️config/🧭️owner-registry/🌱️registration/🧪️tests/🦀️.rs"]
mod window_config_owner_registration_tests;
