//! 🔬️ Integration tests of the `s.fem.fem3d` analysis-settings mutation kind against the committed fixtures, the dispatch enum and the central apply.

extern crate semio_os_kernel as protocol;

#[path = "../../🧬️schema/🧬️mutations/🎛️update-analysis-settings/🧪️tests/⏸️same/🦀️.rs"]
mod update_analysis_settings_edge_same_settings;
#[path = "../../🧬️schema/🧬️mutations/🎛️update-analysis-settings/🧪️tests/🏗️hall/🦀️.rs"]
mod update_analysis_settings_hall_hall_more_modes;
#[path = "../../🧬️schema/🧬️mutations/🎛️update-analysis-settings/🧪️tests/🔢️doubles/🦀️.rs"]
mod update_analysis_settings_doubles_the_buckling_mode_count;
#[path = "../../🧬️schema/🧬️mutations/🎛️update-analysis-settings/🧪️tests/🧨️zero/🦀️.rs"]
mod update_analysis_settings_edge_zero_modes;
#[path = "../../🧬️schema/🧬️mutations/🩹️change-analysis-settings/🧪️tests/✅️applies/🦀️.rs"]
mod change_analysis_settings_applies;
#[path = "../../🧬️schema/🧬️mutations/🩹️change-analysis-settings/🧪️tests/🚫️denies/🦀️.rs"]
mod change_analysis_settings_denies;
#[path = "../../🧬️schema/🧬️mutations/🩹️change-mesh-settings/🧪️tests/✅️applies/🦀️.rs"]
mod change_mesh_settings_applies;
#[path = "../../🧬️schema/🧬️mutations/🩹️change-mesh-settings/🧪️tests/🚫️denies/🦀️.rs"]
mod change_mesh_settings_denies;
#[path = "../../🧬️schema/🧬️mutations/🧩️create-mesh-size/🧪️tests/✅️applies/🦀️.rs"]
mod create_mesh_size_applies;
#[path = "../../🧬️schema/🧬️mutations/🧩️create-mesh-size/🧪️tests/🚫️denies/🦀️.rs"]
mod create_mesh_size_denies;
#[path = "../../🧬️schema/🧬️mutations/🩹️change-mesh-size/🧪️tests/✅️applies/🦀️.rs"]
mod change_mesh_size_applies;
#[path = "../../🧬️schema/🧬️mutations/🩹️change-mesh-size/🧪️tests/🚫️denies/🦀️.rs"]
mod change_mesh_size_denies;
#[path = "../../🧬️schema/🧬️mutations/🗑️delete-mesh-size/🧪️tests/✅️applies/🦀️.rs"]
mod delete_mesh_size_applies;
#[path = "../../🧬️schema/🧬️mutations/🗑️delete-mesh-size/🧪️tests/🚫️denies/🦀️.rs"]
mod delete_mesh_size_denies;
