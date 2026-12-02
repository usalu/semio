//! 🌀️ Exact conic sections, conic face drafts and circular opening offsets over single funded topology slots.

use semio_framework_3d_brep_construction::primitives::SolidPrimitive;
use semio_framework_3d_brep_tolerance::Tol;

#[path = "../🧱️slot-funding/🦀️.rs"]
mod slot_funding;
pub use slot_funding::{remove_topology_slot, store_demand, store_insert, topology_slot_depth};

#[path = "../🪷️conic-face-draft/🦀️.rs"]
mod conic_face_draft;
pub use conic_face_draft::{Conic, ConicBoundary, ConicFacePublication, SectionArc};

#[path = "../📐️conic-section/🦀️.rs"]
mod conic_section;
pub use conic_section::{apex_section, axial_cylinder_section, conic_section, frustum_section};

#[path = "../🕳️circular-opening-offset/🦀️.rs"]
mod circular_opening_offset;
pub use circular_opening_offset::{opening_member, CircularOpeningOffset};
