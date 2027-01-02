//! 🏗️ Native IFC4 representation geometry entry points.
use super::snapshot::{IfcSnapshot,IfcEntity,IfcValue};
use semio_s_artifact_stdio_ifc_geometry as shared;
#[path="📖️reader/🦀️.rs"]
mod reader;
pub use shared::boolean;
pub use shared::units;
pub use shared::preparation;
pub use shared::graph;
pub use reader::Ifc4GeometryGraph;
#[path="retained-render.rs"]
mod retained_render;
pub use retained_render::{GeometryRenderPrimitive, GeometryRenderRead, Ifc4RetainedGeometryRender, Ifc4TriangleNormalStream, Ifc4VertexNormalAccumulator, IfcTriangleNormalContribution, Ifc4MeshWireChunk, Ifc4MeshWireInfo, Ifc4MeshWireStream};
pub use shared::{GeometryMesh,GeometryItemStyle,GeometryIssue,GeometryStatus,GeometryControl,GeometryScene,GeometryPresentation,GeometryLimits,GeometryProgress,CURVE_RELATIVE_TOLERANCE,CURVE_SEGMENTS};
#[cfg(test)]use shared::{cross,subtract,dot};
pub fn project(snapshot:&IfcSnapshot)->GeometryScene{shared::project(&reader::Ifc4GeometryGraph(snapshot))}
pub fn project_controlled(snapshot:&IfcSnapshot,limits:GeometryLimits,progress:&mut dyn FnMut(GeometryProgress)->GeometryControl)->GeometryScene{shared::project_controlled(&reader::Ifc4GeometryGraph(snapshot),limits,progress)}
pub fn project_with(snapshot:&IfcSnapshot,limits:GeometryLimits,progress:&mut dyn FnMut(GeometryProgress)->bool)->GeometryScene{shared::project_with(&reader::Ifc4GeometryGraph(snapshot),limits,progress)}
#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path="🧪️tests/📏️units.rs"]mod unit_tests;
