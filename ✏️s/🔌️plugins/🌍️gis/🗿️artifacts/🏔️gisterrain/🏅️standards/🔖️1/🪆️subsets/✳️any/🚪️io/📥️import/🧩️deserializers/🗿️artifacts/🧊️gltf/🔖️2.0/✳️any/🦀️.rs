//! 🧊️ gisterrain ← gltf: glTF and GLB triangles, placed by their node transforms, sampled into the elevation grid by [`import_snapshot`], read by `s.stdio.semio/v1/mesh`'s own import leaf.
use crate::standards::v1::subsets::any::io::exchange::{import_snapshot, ExchangeError, Notice};
use crate::GisTerrainSnapshot;

pub fn register() {}

pub fn deserialize_bytes(bytes: &[u8], current: &GisTerrainSnapshot) -> Result<(GisTerrainSnapshot, Vec<Notice>), ExchangeError> {
    import_snapshot("gltf", bytes, current)
}
