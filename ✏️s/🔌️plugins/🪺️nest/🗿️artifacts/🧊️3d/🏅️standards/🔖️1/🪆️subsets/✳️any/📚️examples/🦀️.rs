//! 📚️ The bundled nest3d problems: a pallet of mixed cartons with a pinned first layer, a loaded container with an
//! unload order and an additive build volume of irregular meshes. Each Rust builder is the authority its `🗣️.dsl.semio` asset is printed from.

#[path = "🖨️additive-build-volume/🦀️.rs"]
pub mod additive_build_volume;
#[path = "🕸️linked-mesh/🦀️.rs"]
pub mod linked_mesh;
#[path = "🚛️loaded-container/🦀️.rs"]
pub mod loaded_container;
#[path = "📦️mixed-carton-pallet/🦀️.rs"]
pub mod mixed_carton_pallet;

/// 📇️ Every bundled example, in the order the editor's example picker offers them.
pub fn sources() -> Vec<semio_plugin::ExampleSource> {
    vec![mixed_carton_pallet::source(), loaded_container::source(), additive_build_volume::source(), linked_mesh::source()]
}

/// 🗂️ The same roster as a `&'static` slice, for the subset declaration.
pub fn example_source_slice() -> &'static [semio_plugin::ExampleSource] {
    static EXAMPLES: std::sync::OnceLock<Vec<semio_plugin::ExampleSource>> = std::sync::OnceLock::new();
    EXAMPLES.get_or_init(sources).as_slice()
}

#[cfg(test)]
#[path = "🧪️tests/🧩️outcome/🦀️.rs"]
mod outcome;
