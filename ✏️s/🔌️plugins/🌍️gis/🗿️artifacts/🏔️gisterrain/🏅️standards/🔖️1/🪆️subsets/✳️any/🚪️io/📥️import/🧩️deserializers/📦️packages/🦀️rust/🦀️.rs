//! 🏔️ Relocated terrain mesh import leaves, sharing the terrain exchange owner.

pub use semio_s_artifact_gis_gisterrain_inferences::{GisTerrainSnapshot, standards};

#[path = "../../🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs"]
pub mod gltf_leaf;
pub mod gltf { pub mod v2_0 { pub use crate::gltf_leaf as any; } }
#[path = "../../🗿️artifacts/🗿️obj/🔖️3.0/✳️any/🦀️.rs"]
pub mod obj_leaf;
pub mod obj { pub mod v3_0 { pub use crate::obj_leaf as any; } }
#[path = "../../🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs"]
pub mod stl_leaf;
pub mod stl { pub mod v_ascii { pub use crate::stl_leaf as any; } }
#[path = "../../🗿️artifacts/🧱️ply/🔖️1.0/✳️any/🦀️.rs"]
pub mod ply_leaf;
pub mod ply { pub mod v1_0 { pub use crate::ply_leaf as any; } }
#[path = "../../🗿️artifacts/☁️las/🔖️1.0/✳️any/🦀️.rs"]
pub mod las_leaf;
pub mod las { pub mod v1_0 { pub use crate::las_leaf as any; } }
#[path = "../../🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs"]
pub mod dwg_leaf;
pub mod dwg { pub mod v_ac1024 { pub use crate::dwg_leaf as any; } }
#[path = "../../🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs"]
pub mod dxf_leaf;
pub mod dxf { pub mod v_r12 { pub use crate::dxf_leaf as any; } }

#[cfg(test)]
#[path = "../../🧪️tests/🦀️.rs"]
mod tests;
