//! 🧪️ The `door` domain's committed vectors, each held to the fixture laws through the aggregate.

extern crate semio_os_kernel as protocol;
extern crate semio_s_artifact_energy_model_mut_door as door_mutations;
extern crate semio_s_artifact_energy_model_mut_door_properties as door_properties_mutations;
extern crate semio_s_artifact_energy_model_mutation_fixtures as fixtures;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_artifact_energy_model_mutations as mutations;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;

#[path = "."]
mod change_door_height {
    pub use crate::door_properties_mutations::change_door_height::*;
    #[path = "../../🚪️door/⛩️change-height/🧪️tests/⏸️keeps/🦀️.rs"]
    mod tests_keeps;
    #[path = "../../🚪️door/⛩️change-height/🧪️tests/⛔️refuses/🦀️.rs"]
    mod tests_refuses;
    #[path = "../../🚪️door/⛩️change-height/🧪️tests/✅️raises/🦀️.rs"]
    mod tests_raises;
}

#[path = "."]
mod rename_door {
    pub use crate::door_mutations::rename_door::*;
    #[path = "../../🚪️door/🔐️rename/🧪️tests/⏸️keeps/🦀️.rs"]
    mod tests_keeps;
    #[path = "../../🚪️door/🔐️rename/🧪️tests/⛔️refuses/🦀️.rs"]
    mod tests_refuses;
    #[path = "../../🚪️door/🔐️rename/🧪️tests/✅️renames/🦀️.rs"]
    mod tests_renames;
}

#[path = "."]
mod change_door_sill_height {
    pub use crate::door_properties_mutations::change_door_sill_height::*;
    #[path = "../../🚪️door/🕌️change-sill-height/🧪️tests/⏸️keeps/🦀️.rs"]
    mod tests_keeps;
    #[path = "../../🚪️door/🕌️change-sill-height/🧪️tests/⛔️refuses/🦀️.rs"]
    mod tests_refuses;
    #[path = "../../🚪️door/🕌️change-sill-height/🧪️tests/✅️raises/🦀️.rs"]
    mod tests_raises;
}

#[path = "."]
mod delete_door {
    pub use crate::door_mutations::delete_door::*;
    #[path = "../../🚪️door/🗝️delete/🧪️tests/⛔️refuses/🦀️.rs"]
    mod tests_refuses;
    #[path = "../../🚪️door/🗝️delete/🧪️tests/✅️removes/🦀️.rs"]
    mod tests_removes;
}

#[path = "."]
mod change_door_area {
    pub use crate::door_properties_mutations::change_door_area::*;
    #[path = "../../🚪️door/🚏️change-area/🧪️tests/⏸️keeps/🦀️.rs"]
    mod tests_keeps;
    #[path = "../../🚪️door/🚏️change-area/🧪️tests/⛔️refuses/🦀️.rs"]
    mod tests_refuses;
    #[path = "../../🚪️door/🚏️change-area/🧪️tests/✅️grows/🦀️.rs"]
    mod tests_grows;
}

#[path = "."]
mod create_door {
    pub use crate::door_mutations::create_door::*;
    #[path = "../../🚪️door/🛎️create/🧪️tests/⛔️refuses/🦀️.rs"]
    mod tests_refuses;
    #[path = "../../🚪️door/🛎️create/🧪️tests/✅️adds/🦀️.rs"]
    mod tests_adds;
    #[path = "../../🚪️door/🛎️create/🧪️tests/✅️adds-glazed/🦀️.rs"]
    mod tests_adds_glazed;
}

#[path = "."]
mod change_door_surface {
    pub use crate::door_properties_mutations::change_door_surface::*;
    #[path = "../../🚪️door/🛗️change-surface/🧪️tests/⏸️keeps/🦀️.rs"]
    mod tests_keeps;
    #[path = "../../🚪️door/🛗️change-surface/🧪️tests/⛔️refuses/🦀️.rs"]
    mod tests_refuses;
    #[path = "../../🚪️door/🛗️change-surface/🧪️tests/✅️moves/🦀️.rs"]
    mod tests_moves;
}

#[path = "."]
mod replace_door_vertices {
    pub use crate::door_properties_mutations::replace_door_vertices::*;
    #[path = "../../🚪️door/🧵️replace-vertices/🧪️tests/⏸️keeps/🦀️.rs"]
    mod tests_keeps;
    #[path = "../../🚪️door/🧵️replace-vertices/🧪️tests/⛔️refuses/🦀️.rs"]
    mod tests_refuses;
    #[path = "../../🚪️door/🧵️replace-vertices/🧪️tests/✅️reshapes/🦀️.rs"]
    mod tests_reshapes;
}

#[path = "."]
mod change_door_construction {
    pub use crate::door_properties_mutations::change_door_construction::*;
    #[path = "../../🚪️door/🪜️change-construction/🧪️tests/⏸️keeps/🦀️.rs"]
    mod tests_keeps;
    #[path = "../../🚪️door/🪜️change-construction/🧪️tests/⛔️refuses/🦀️.rs"]
    mod tests_refuses;
    #[path = "../../🚪️door/🪜️change-construction/🧪️tests/✅️glazes/🦀️.rs"]
    mod tests_glazes;
}
