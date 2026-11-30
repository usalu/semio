//! 🔭️ One integration test target of `semio-s-artifact-cad-cad-mutations`: the binary codec laws and the eight model-slot fixture laws that need the `cad-host` dev dependency, linked once instead of nine times (each former target linked the whole static closure of the crate).

#[path = "../../../../🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs"]
mod cad_binary_mutations;
#[path = "../../🧱create-shape-model/🧪️tests/🧱️rehandles/🦀️.rs"]
mod cad_create_shape_model;
#[path = "../../🧨delete-shape-model/🧪️tests/🕳️vacates-the-shape-slot/🦀️.rs"]
mod cad_delete_shape_model;
#[path = "../../🏢create-building-model/🧪️tests/🏢️rehandles/🦀️.rs"]
mod cad_create_building_model;
#[path = "../../💥delete-building-model/🧪️tests/🏚️vacates/🦀️.rs"]
mod cad_delete_building_model;
#[path = "../../⚡create-energy-model/🧪️tests/⚡️rehandles/🦀️.rs"]
mod cad_create_energy_model;
#[path = "../../🔌delete-energy-model/🧪️tests/🔌️vacates/🦀️.rs"]
mod cad_delete_energy_model;
#[path = "../../🏛️create-structure-classic-model/🧪️tests/🏛️rehandles/🦀️.rs"]
mod cad_create_structure_classic_model;
#[path = "../../💣delete-structure-classic-model/🧪️tests/🏚️vacates/🦀️.rs"]
mod cad_delete_structure_classic_model;
