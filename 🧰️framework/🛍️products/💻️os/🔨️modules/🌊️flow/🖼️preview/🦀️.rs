//! 🖼️ Domain-neutral preview of an evaluated flow graph: which nodes are shown, their shapes item by item, the canvas layers of drawings, the meshes of geometry and the tessellate round trip that fills them.
#![allow(clippy::result_large_err)]

#[path = "🧩️items/🦀️.rs"]
mod items;
pub use items::*;

#[path = "🎯️selection/🦀️.rs"]
mod selection;
pub use selection::*;

#[path = "✏️drawing/🦀️.rs"]
mod drawing;
pub use drawing::*;

#[path = "🧊️mesh/🦀️.rs"]
mod mesh;
pub use mesh::*;

#[path = "🗃️table/🦀️.rs"]
mod table;
pub use table::*;

#[path = "🎬️payload/🦀️.rs"]
mod payload;
pub use payload::*;

#[path = "📥️tessellation/🦀️.rs"]
mod tessellation;
pub use tessellation::*;
