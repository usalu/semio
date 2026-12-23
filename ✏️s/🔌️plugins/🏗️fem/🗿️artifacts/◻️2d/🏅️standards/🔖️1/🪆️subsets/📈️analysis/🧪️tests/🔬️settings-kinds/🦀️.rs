//! 🔬️ Integration tests of the `s.fem.fem2d` analysis-settings mutation kind against the committed fixtures, the dispatch enum and the central apply.

extern crate semio_os_kernel as protocol;

#[path = "../../🧬️schema/🧬️mutations/🎛️update-analysis-settings/🧪️tests/🎚️raises/🦀️.rs"]
mod update_analysis_settings_raises_the_mode_counts_and_tightens_the_deformation_scale;
#[path = "../../🧬️schema/🧬️mutations/🎛️update-analysis-settings/🧪️tests/🔁️keeps/🦀️.rs"]
mod update_analysis_settings_keeps_the_analysis_settings_exactly_as_they_are;
#[path = "../../🧬️schema/🧬️mutations/🎛️update-analysis-settings/🧪️tests/🔢️doubles/🦀️.rs"]
mod update_analysis_settings_doubles_the_modal_count_and_halves_the_deformation_scale;
#[path = "../../🧬️schema/🧬️mutations/🎛️update-analysis-settings/🧪️tests/🚫️denies/🦀️.rs"]
mod update_analysis_settings_refuses_an_analysis_configured_to_extract_zero_modal_modes;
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
