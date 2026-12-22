//! 💡️ The law of declared inferences: each runs through [`semio_plugin_decl_registry::snapshot_inference_service`] on its artifact's default snapshot, and ajv validates the value against the declared JSON schema. Geometry (generation3d), gismap, gltf and wfc own their services and laws.

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
