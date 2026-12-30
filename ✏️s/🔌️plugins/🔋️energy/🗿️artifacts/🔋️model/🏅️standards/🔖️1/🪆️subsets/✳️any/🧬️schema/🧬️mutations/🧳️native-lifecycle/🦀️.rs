//! 🌱️ Native Energy row birth and deletion pipelines compose the actual original typed sources of the native mutation base.
extern crate semio_os_kernel as protocol;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
extern crate semio_s_artifact_energy_model_diff as diff;
#[macro_use] extern crate semio_s_artifact_energy_model_native_mutations;
use semio_s_artifact_energy_model_native_mutations::{leaf,reference,row,scalar,owned,text,custody,retained};

#[cfg(test)]use semio_framework_value_testing_allocator as _;

#[cfg(test)]extern crate semio_s_plugin_energy_engine_model as model;
#[cfg(test)]extern crate semio_s_plugin_energy_engine_schedule as schedule;

#[path="🌱️construction/🦀️.rs"]pub mod construction;

#[path="✂️deletion/🦀️.rs"]pub mod deletion;
#[path="🌬️air-design/🦀️.rs"]pub mod air_design;

#[path="🌐️plane/🦀️.rs"]pub mod plane;
#[path="🔲️adjacency/🦀️.rs"]pub mod adjacency;
