//! 🧭️ The construction plane a window draws on. The engine works in the plane's own frame: the scene and every pointer
//! point go in through [`WorkPlane::scene_to_local`] / [`WorkPlane::to_local`], previews and commit outcomes come back
//! through [`WorkPlane::to_world`] / [`WorkPlane::outcome_to_world`], so every drawing tool and the grid snap use the plane.
//! @see [`super::CommitOutcome`]

use super::results::CreatedObject;
use super::scene::{add, cross, dot, sub, unit, CommitScene, Point};
use super::{parse_vec3, CommitOutcome, CommitRefusal, RefusalReason, Request};
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use semio_s_artifact_cad_cad_model::snapshot::CadConstructionPlane;

/// 🌍️ The ids of the three world planes, which are no document entries.
pub const WORLD_PLANE_IDS: [&str; 3] = ["world.xy", "world.xz", "world.yz"];

/// 📐️ An origin and two orthonormal axes; the normal is `x_axis × y_axis`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkPlane {
    pub origin: Point,
    pub x_axis: Point,
    pub y_axis: Point,
}

impl Default for WorkPlane {
    fn default() -> Self {
        Self { origin: [0.0; 3], x_axis: [1.0, 0.0, 0.0], y_axis: [0.0, 1.0, 0.0] }
    }
}

/// 🧮️ The Hamilton product `a ⊗ b` of two `[x, y, z, w]` quaternions.
fn product(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let ([ax, ay, az, aw], [bx, by, bz, bw]) = (a, b);
    [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]
}

impl WorkPlane {
    /// 🔎️ The plane `id` names among the world planes and the document's `planes`; an unknown or empty id is the ground plane.
    pub fn resolve(id: &str, planes: &[CadConstructionPlane]) -> Self {
        match id {
            "world.xz" => Self { origin: [0.0; 3], x_axis: [1.0, 0.0, 0.0], y_axis: [0.0, 0.0, 1.0] },
            "world.yz" => Self { origin: [0.0; 3], x_axis: [0.0, 1.0, 0.0], y_axis: [0.0, 0.0, 1.0] },
            _ => planes.iter().find(|plane| plane.id == id).map_or_else(Self::default, |plane| Self { origin: plane.origin, x_axis: plane.x_axis, y_axis: plane.y_axis }),
        }
    }

    /// 📐️ The plane through `origin` whose X axis points at `along` and whose half plane of positive Y holds `toward`.
    pub fn through(origin: Point, along: Point, toward: Point) -> Option<Self> {
        let x_axis = unit(sub(along, origin))?;
        let side = sub(toward, origin);
        let y_axis = unit(sub(side, super::scene::scale(x_axis, dot(side, x_axis))))?;
        Some(Self { origin, x_axis, y_axis })
    }

    pub fn is_ground(&self) -> bool {
        *self == Self::default()
    }

    pub fn normal(&self) -> Point {
        cross(self.x_axis, self.y_axis)
    }

    /// 🌀️ The rotation taking the world axes onto the plane axes, `[x, y, z, w]`.
    pub fn quaternion(&self) -> [f64; 4] {
        let (x, y, z) = (self.x_axis, self.y_axis, self.normal());
        let trace = x[0] + y[1] + z[2];
        if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            [(y[2] - z[1]) / s, (z[0] - x[2]) / s, (x[1] - y[0]) / s, 0.25 * s]
        } else if x[0] > y[1] && x[0] > z[2] {
            let s = (1.0 + x[0] - y[1] - z[2]).sqrt() * 2.0;
            [0.25 * s, (y[0] + x[1]) / s, (z[0] + x[2]) / s, (y[2] - z[1]) / s]
        } else if y[1] > z[2] {
            let s = (1.0 + y[1] - x[0] - z[2]).sqrt() * 2.0;
            [(y[0] + x[1]) / s, 0.25 * s, (z[1] + y[2]) / s, (z[0] - x[2]) / s]
        } else {
            let s = (1.0 + z[2] - x[0] - y[1]).sqrt() * 2.0;
            [(z[0] + x[2]) / s, (z[1] + y[2]) / s, 0.25 * s, (x[1] - y[0]) / s]
        }
    }

    /// ➡️ A plane-frame direction in world terms.
    pub fn vector_to_world(&self, vector: Point) -> Point {
        let normal = self.normal();
        std::array::from_fn(|axis| self.x_axis[axis] * vector[0] + self.y_axis[axis] * vector[1] + normal[axis] * vector[2])
    }

    pub fn vector_to_local(&self, vector: Point) -> Point {
        [dot(vector, self.x_axis), dot(vector, self.y_axis), dot(vector, self.normal())]
    }

    /// 📍️ A plane-frame point in world terms.
    pub fn to_world(&self, point: Point) -> Point {
        add(self.origin, self.vector_to_world(point))
    }

    pub fn to_local(&self, point: Point) -> Point {
        self.vector_to_local(sub(point, self.origin))
    }

    fn place_in_world(&self, object: &mut CadObject) {
        object.origin = self.to_world(object.origin);
        object.orientation = Some(product(self.quaternion(), object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0])));
    }

    fn place_in_plane(&self, object: &mut CadObject) {
        let [x, y, z, w] = self.quaternion();
        object.origin = self.to_local(object.origin);
        object.orientation = Some(product([-x, -y, -z, w], object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0])));
    }

    /// 🎬️ The world scene as seen from the plane; object geometry is object-local and keeps standing in its object.
    pub fn scene_to_local(&self, mut scene: CommitScene) -> CommitScene {
        if !self.is_ground() {
            scene.objects.iter_mut().for_each(|object| self.place_in_plane(object));
        }
        scene
    }

    fn created_to_world(&self, created: &mut [CreatedObject]) {
        created.iter_mut().for_each(|created| self.place_in_world(&mut created.object));
    }

    /// 🏁️ A commit computed in the plane frame as the document takes it.
    pub fn outcome_to_world(&self, mut outcome: CommitOutcome) -> CommitOutcome {
        if self.is_ground() {
            return outcome;
        }
        match &mut outcome {
            CommitOutcome::Objects(objects) => objects.iter_mut().for_each(|object| self.place_in_world(object)),
            CommitOutcome::Curves(created) => self.created_to_world(created),
            CommitOutcome::Replace(replacement) => self.created_to_world(&mut replacement.created),
            CommitOutcome::Move { delta, .. } | CommitOutcome::Copy { delta, .. } => *delta = self.vector_to_world(*delta),
            CommitOutcome::Rotate { axis, offsets, .. } => {
                *axis = self.vector_to_world(*axis);
                offsets.iter_mut().for_each(|(_, offset)| *offset = self.vector_to_world(*offset));
            }
            CommitOutcome::Scale { offsets, .. } => offsets.iter_mut().for_each(|(_, offset)| *offset = self.vector_to_world(*offset)),
            CommitOutcome::Annotate(annotation) => {
                annotation.anchors.iter_mut().for_each(|anchor| anchor.point = self.to_world(anchor.point));
                annotation.offset = self.vector_to_world(annotation.offset);
                annotation.axis = self.vector_to_world(annotation.axis);
            }
            CommitOutcome::Plane(plane) => {
                plane.origin = self.to_world(plane.origin);
                plane.x_axis = self.vector_to_world(plane.x_axis);
                plane.y_axis = self.vector_to_world(plane.y_axis);
            }
            CommitOutcome::Measured(_) | CommitOutcome::Delegated | CommitOutcome::Rejected(_) => {}
        }
        outcome
    }
}

fn plane_outcome(request: &Request<'_, impl Fn(&str) -> String>, plane: WorkPlane) -> CommitOutcome {
    CommitOutcome::Plane(Box::new(CadConstructionPlane { id: (request.next_id)("plane"), label: String::new(), origin: plane.origin, x_axis: plane.x_axis, y_axis: plane.y_axis, layer: String::new() }))
}

/// 📐️ The plane of three picked points: its origin, a point on its X axis and a point on its positive Y side.
pub fn three_points(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let point = |key: &str| request.params.get(key).and_then(parse_vec3).ok_or(RefusalReason::DegenerateWorkPlane);
    let plane = WorkPlane::through(point("origin")?, point("along")?, point("toward")?).ok_or(RefusalReason::DegenerateWorkPlane)?;
    Ok(plane_outcome(request, plane))
}

/// 🔲️ The plane of a picked flat face or plane object: at its first corner, X along its first side, Z along its normal.
pub fn from_face(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let id = request.params.get("faceId").and_then(|value| value.as_str()).ok_or(RefusalReason::SelectFace)?;
    let plane = match request.scene.component(id) {
        Some(face) => {
            let corners = face.outline().ok_or_else(|| RefusalReason::NotPlaneSurface.of(id))?;
            let normal = face.normal().ok_or(RefusalReason::DegenerateWorkPlane)?;
            WorkPlane::through(corners[0], corners[1], add(corners[0], cross(normal, sub(corners[1], corners[0]))))
        }
        None => {
            let [a, b, _, d] = request.scene.plane_corners(id).ok_or_else(|| RefusalReason::NotPlaneSurface.of(id))?;
            WorkPlane::through(a, b, d)
        }
    };
    Ok(plane_outcome(request, plane.ok_or(RefusalReason::DegenerateWorkPlane)?))
}
