//! 🐚️ Shell work records: inflate, orient, fill holes, bridge and boundary extrude with their budgeted stepping.

use semio_framework_3d_mesh_document::*;
use semio_framework_3d_mesh_reconstruction::{MeshSourceSnapshot as Snapshot,MeshTopologyBuild as Build,MeshSourceRemap as SourceAttributeRemap};
use semio_framework_3d_mesh_contract::{MeshPolygonSoup as Soup,MeshSourceVertex as SourceVertex};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress};

#[path = "../🎈️inflate-orient-and-fill-holes/🦀️.rs"]
mod inflate_orient_and_fill_holes;
pub use inflate_orient_and_fill_holes::{FillHoles, Inflate, Orient, ShellWinding};

#[path = "../🌉️bridge/🦀️.rs"]
mod bridge;
pub use bridge::Bridge;

#[path = "../📏️boundary-extrude/🦀️.rs"]
mod boundary_extrude;
pub use boundary_extrude::BoundaryExtrude;

impl semio_framework_value::retirement::RetireOwned for Inflate {
    type RetirementCursor=semio_framework_value::retirement_fields_type!(Snapshot,Vec<FaceId>,HistoryFoldSet<u32>,HistoryFoldIndex<u32,Vec3>,HistoryFoldIndex<(u32,u32),(u32,u32,usize,u32)>,HistoryFoldSet<(u32,u32)>,HistoryFoldIndex<u32,u32>,Soup,Vec<Vec<u32>>,Vec<u32>,Vec<u32>,Option<Build>,Vec<SourceVertex>,Vec<u32>,Vec<u32>,Option<SourceAttributeRemap>);
    fn retirement_seed(self)->Self::RetirementCursor {semio_framework_value::retirement_fields_seed!(self.snapshot,self.input,self.selected,self.normals,self.boundary,self.edges,self.displaced,self.soup,self.borders,self.inner,self.corners,self.build,self.vertex_sources,self.source_faces,self.border_faces,self.attributes)}
    fn controlled_retirement_supported()->bool {true}
}
impl semio_framework_value::retirement::RetireOwned for Orient {
    type RetirementCursor=semio_framework_value::retirement_fields_type!(Option<Vec<FaceId>>,Snapshot,Option<SourceAttributeRemap>,HistoryFoldIndex<(u32,u32),Vec<(usize,bool)>>,Vec<(u32,u32)>,Vec<Vec<(usize,bool)>>,Vec<usize>,Vec<bool>,Vec<bool>,Vec<u8>,Vec<usize>,Option<Build>);
    fn retirement_seed(self)->Self::RetirementCursor {semio_framework_value::retirement_fields_seed!(self.input,self.snapshot,self.attributes,self.edges,self.keys,self.adjacency,self.component,self.outward_flip,self.flipped,self.flip_incidence,self.stack,self.build)}
    fn controlled_retirement_supported()->bool {true}
}
impl semio_framework_value::retirement::RetireOwned for FillHoles {
    type RetirementCursor=semio_framework_value::retirement_fields_type!(Snapshot,HistoryFoldSet<u32>,Vec<u32>,Vec<u32>,Vec<u32>,Vec<u32>,Vec<Option<u32>>,Vec<Option<u32>>,Vec<Vec<u32>>,Option<SourceAttributeRemap>,Option<Build>);
    fn retirement_seed(self)->Self::RetirementCursor {semio_framework_value::retirement_fields_seed!(self.snapshot,self.visited,self.vertices,self.boundary_edges,self.cap,self.cap_faces,self.corner_sources,self.edge_sources,self.face_sources,self.attributes,self.build)}
    fn controlled_retirement_supported()->bool {true}
}
