//! 🧿️ Original planar polygon and conic face publication over the live native B-Rep registry.

use semio_framework_3d_brep_construction::primitives::SolidPrimitive;
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_native_registry::{evec, pnt, primitive_handle, vec3, AnalyticTransform, BrepRegistry, Entity, PolygonWirePublication, PolygonWireRecipe, SolidProvenance, SolidPublication};
use semio_framework_3d_brep_representation::arena::{EdgeId, FaceId};
use semio_framework_3d_brep_representation::contract::Vec3 as EVec3;
use semio_framework_3d_brep_representation::topology::history::PersistentLabel;
use semio_framework_3d_brep_representation::topology::{Body, EntityRef, Wire};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::matrix::Frame3;
use semio_framework_3d_brep_vector::{Pnt3, Vec3 as NativeVec3};
use semio_framework_value::{ValueError, ValueRefusalKind};

#[path = "../📐️polygon-face-publication/🦀️.rs"]
mod polygon_face_publication;
pub use polygon_face_publication::{MappedPolygonFacePublishing, PolygonFacePublication, PolygonFacePublishing, PolygonSectionSet, SECTION_FACE_LIMIT};

#[path = "../🪷️conic-face-publication/🦀️.rs"]
mod conic_face_publication;
pub use conic_face_publication::{ConicFacePublication, ConicFacePublishing, SectionPlan};
