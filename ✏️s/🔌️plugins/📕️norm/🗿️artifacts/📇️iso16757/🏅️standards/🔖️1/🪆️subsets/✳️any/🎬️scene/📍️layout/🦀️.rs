//! 📍️ Layout: where every geometry object stands. Persisted placements win; otherwise the documented default rule applies (golden-tested): objects run along world `+X` (their depth) in id order with a 0.5 m gap, their footprint starting at the origin.

use super::kit::v3;
use super::model::part_2::solid::{self, Effort, Primitive, Shape, SolidError};
use super::model::part_2::{BoundingBox, GeometryObject};
use super::model::Iso16757Snapshot;
use super::scene::Vec3;
use std::collections::BTreeMap;

pub use super::scene::projection_kit::Placement;

pub const OBJECT_GAP: f64 = 0.5;

/// 📍️ One resolved object pose: the world position of the object's local origin. Object space is the schema convention (x width, y height, z depth); the world is Z-up, so the cyclic map `(x, y, z) -> (z, x, y)` stands depth along `+X`, width along `+Y` and height along `+Z` (a rotation, handedness kept).
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub origin: Vec3,
}

impl Pose {
    pub fn at(&self, x: f64, y: f64, z: f64) -> Vec3 {
        v3(self.origin.x + z, self.origin.y + x, self.origin.z + y)
    }

    /// 🧭️ The world direction of the object axis `axis` (0 width, 1 height, 2 depth).
    pub fn dir(axis: usize) -> Vec3 {
        [Vec3::Y, Vec3::Z, Vec3::X][axis].clone()
    }
}

/// 🧱️ One drawn primitive in the world frame of its object: the shared definition of [`model::part_2::solid`] with rotations and translations applied.
pub type Leaf = Primitive;

/// 📦️ The exact axis-aligned extent `(min, max)` of one leaf, rotation included.
pub fn leaf_extent(leaf: &Leaf) -> ([f64; 3], [f64; 3]) {
    let b = leaf.bounds();
    (b.min, b.max)
}

/// 🚧️ Whether a box lies within the coordinates this application draws.
pub fn drawable(bounds: &BoundingBox) -> bool {
    solid::within_model(&bounds.min) && solid::within_model(&bounds.max)
}

/// 📦️ The extent of an object: its shape leaves together with its space envelopes and surfaces, as far as they are drawn; a shape that cannot be placed gives its cause.
pub fn extent(document: &Iso16757Snapshot, object: &GeometryObject) -> Result<BoundingBox, SolidError> {
    let found = object.shape.as_ref().map(|shape| solid::placed_primitives(shape, &document.geometry)).transpose()?.unwrap_or_default();
    Ok(extent_of(&found, object))
}

/// 📦️ [`extent`] of an object whose shape leaves are `found`.
pub fn extent_of(found: &[Leaf], object: &GeometryObject) -> BoundingBox {
    let parts = object.spaces.iter().map(|s| &s.bounds).chain(object.surfaces.iter().map(|s| &s.bounds)).filter(|bounds| drawable(bounds));
    let (mut min, mut max) = ([f64::MAX; 3], [f64::MIN; 3]);
    for (lo, hi) in found.iter().map(leaf_extent).chain(parts.map(|bounds| (bounds.min, bounds.max))) {
        for axis in 0..3 {
            min[axis] = min[axis].min(lo[axis]);
            max[axis] = max[axis].max(hi[axis]);
        }
    }
    if min[0] == f64::MAX { BoundingBox { min: [0.0; 3], max: [0.1; 3] } } else { BoundingBox { min, max } }
}

/// 🏷️ The detailed body or the symbol of an object in English and German, as the geometry window calls them.
pub fn body_name(id: &str, symbolic: bool) -> (String, String) {
    let (en, de) = if symbolic { ("Symbolic representation", "Sinnbild") } else { ("Detailed body", "Detailkörper") };
    (format!("{en} of '{id}'"), format!("{de} von '{id}'"))
}

/// 🚧️ One place of an object that is not drawn, and the cause.
#[derive(Clone, Debug, PartialEq)]
pub struct Undrawn {
    pub object: String,
    pub place: (String, String),
    pub cause: SolidError,
}

/// 🚧️ The vertices of all bodies of one drawing up to which round bodies are drawn fine.
pub const MAX_FINE_VERTICES: usize = 100_000;

/// ⚪️ How many sides and rings round bodies are drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roundness {
    pub cylinder_sides: u32,
    pub sphere_rings: u32,
    pub sphere_sides: u32,
}

impl Roundness {
    pub const FINE: Self = Self { cylinder_sides: 16, sphere_rings: 6, sphere_sides: 12 };
    pub const COARSE: Self = Self { cylinder_sides: 8, sphere_rings: 3, sphere_sides: 6 };

    /// 🔢️ The vertices of one primitive.
    pub fn vertices(self, shape: Shape) -> usize {
        match shape {
            Shape::Box(_) => 8,
            Shape::Cylinder(..) => 2 * self.cylinder_sides as usize,
            Shape::Sphere(_) => (self.sphere_rings as usize + 1) * self.sphere_sides as usize,
        }
    }
}

impl Default for Roundness {
    fn default() -> Self {
        Self::FINE
    }
}

/// 📍️ All resolved object poses of one projection with the bodies to draw. All bodies share one amount of work, granted in id order.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    objects: BTreeMap<String, (Pose, Vec<Leaf>)>,
    undrawn: Vec<Undrawn>,
    roundness: Roundness,
}

impl Layout {
    pub fn of(document: &Iso16757Snapshot, placements: &[Placement]) -> Self {
        let mut layout = Self::default();
        let (mut cursor, mut effort) = (0.0, Effort::drawing());
        for (id, object) in document.geometry.objects.iter() {
            let body = object.shape.as_ref().or(object.symbolic.as_ref()).map(|shape| solid::placed_primitives_within(shape, &document.geometry, &mut effort));
            let whole = object.spaces.iter().all(|s| drawable(&s.bounds)) && object.surfaces.iter().all(|s| drawable(&s.bounds)) && object.ports.iter().all(|p| solid::within_model(&p.position));
            if let Some(Err(cause)) = &body {
                layout.undrawn.push(Undrawn { object: id.clone(), place: body_name(id, object.shape.is_none()), cause: *cause });
            }
            if !whole {
                layout.undrawn.push(Undrawn { object: id.clone(), place: (format!("Spaces, surfaces or ports of '{id}'"), format!("Räume, Flächen oder Anschlüsse von '{id}'")), cause: SolidError::OutsideModel });
            }
            let found = body.and_then(Result::ok).unwrap_or_default();
            let bounds = extent_of(if object.shape.is_some() { &found } else { &[] }, object);
            let pose = match placements.iter().find(|p| &p.entity_id == id) {
                Some(p) => Pose { origin: p.origin.clone() },
                None => Pose { origin: v3(cursor - bounds.min[2], -bounds.min[0], -bounds.min[1].min(0.0)) },
            };
            cursor += (bounds.max[2] - bounds.min[2]).max(0.1) + OBJECT_GAP;
            layout.objects.insert(id.clone(), (pose, found));
        }
        let fine: usize = layout.objects.values().flat_map(|(_, body)| body).map(|leaf| Roundness::FINE.vertices(leaf.shape)).sum();
        if fine > MAX_FINE_VERTICES {
            layout.roundness = Roundness::COARSE;
        }
        layout
    }

    pub fn pose(&self, object: &str) -> Option<&Pose> {
        self.objects.get(object).map(|(pose, _)| pose)
    }

    /// 🌳️ The primitives of the body of `object`, or of its symbolic shape without one, references resolved; a cyclic, incomplete or too large tree has none.
    pub fn body(&self, object: &str) -> &[Leaf] {
        self.objects.get(object).map_or(&[], |(_, body)| body)
    }

    /// ⚪️ The roundness all bodies of this drawing share: coarse beyond [`MAX_FINE_VERTICES`].
    pub fn roundness(&self) -> Roundness {
        self.roundness
    }

    /// 🚧️ What is missing from the drawing: bodies that cannot be placed, and spaces, surfaces or ports outside the range of our model.
    pub fn undrawn(&self) -> &[Undrawn] {
        &self.undrawn
    }
}
