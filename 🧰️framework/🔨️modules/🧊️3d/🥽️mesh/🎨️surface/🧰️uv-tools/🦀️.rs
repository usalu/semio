//! 🧰️ Editing the texture channel of a mesh: islands, projections, seams by angle, moves, snapping, alignment and stretch. Every function
//! reads the mesh and answers the new corner coordinates, so a live preview and the confirmed edit are the same call and topology, seams and
//! paint stay as they are. A corner is named by its half-edge id.

use super::super::*;
use std::collections::{BTreeMap, BTreeSet};

/// 🧭️ A document axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvAxis {
    X,
    Y,
    Z,
}

/// 🎥️ The frame a surface is seen from: the screen axes, the eye, and the vertical field of view in degrees for a perspective view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UvView {
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub eye: [f32; 3],
    pub fov: Option<f32>,
}

impl UvView {
    /// 🧭️ The orthographic view along one axis, looking against it.
    pub fn along(axis: UvAxis) -> Self {
        let (right, up) = match axis {
            UvAxis::X => ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
            UvAxis::Y => ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
            UvAxis::Z => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        };
        Self { right, up, eye: [0.0; 3], fov: None }
    }

    /// 🎥️ The perspective view of a camera at `eye` looking at `target` with `up` overhead; `None` when the two directions coincide.
    pub fn camera(eye: [f32; 3], target: [f32; 3], up: [f32; 3], fov: f32) -> Option<Self> {
        let forward = Vec3(target).sub(Vec3(eye)).normalize();
        let right = forward.cross(Vec3(up)).normalize();
        (right.length() > 0.5 && fov > 0.0 && fov < 180.0).then(|| Self { right: right.0, up: right.cross(forward).0, eye, fov: Some(fov) })
    }
}

/// 📽️ How faces are projected onto the texture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UvProjection {
    Planar(UvView),
    Box,
    Cylinder(UvAxis),
}

/// 🧲️ Scale, then turn (radians, counter-clockwise), about `pivot`, then move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UvTransform {
    pub pivot: [f32; 2],
    pub translate: [f32; 2],
    pub angle: f32,
    pub scale: [f32; 2],
}

impl Default for UvTransform {
    fn default() -> Self {
        Self { pivot: [0.0; 2], translate: [0.0; 2], angle: 0.0, scale: [1.0; 2] }
    }
}

impl UvTransform {
    /// 📍️ Where `point` goes.
    pub fn apply(&self, point: [f32; 2]) -> [f32; 2] {
        let (sin, cos) = f64::from(self.angle).sin_cos();
        let local: [f64; 2] = std::array::from_fn(|axis| (f64::from(point[axis]) - f64::from(self.pivot[axis])) * f64::from(self.scale[axis]));
        let turned = [local[0] * cos - local[1] * sin, local[0] * sin + local[1] * cos];
        std::array::from_fn(|axis| (f64::from(self.pivot[axis]) + turned[axis] + f64::from(self.translate[axis])) as f32)
    }
}

/// 📏️ Which side of their common rectangle the islands line up on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvAlign {
    Left,
    Right,
    Bottom,
    Top,
    CenterU,
    CenterV,
}

fn rectangle(points: impl Iterator<Item = [f32; 2]>) -> ([f32; 2], [f32; 2]) {
    points.fold(([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]), |(low, high), point| ([low[0].min(point[0]), low[1].min(point[1])], [high[0].max(point[0]), high[1].max(point[1])]))
}

impl HalfedgeMesh {
    fn corner_texture(&self, corner: u32) -> MeshResult<[f32; 2]> {
        self.corner_uv(EdgeId(corner))
    }

    /// ✍️ Writes the coordinates of the named corners into the texture channel.
    pub fn set_corner_uvs(&mut self, rows: &[(u32, [f32; 2])]) -> MeshResult<()> {
        if rows.iter().any(|(corner, uv)| *corner as usize >= self.halfedges.len() || uv.iter().any(|value| !value.is_finite())) {
            return Err(MeshKernelError::InvalidHandle);
        }
        if rows.is_empty() {
            return Ok(());
        }
        let name = self.attributes.iter().filter(|(_, attribute)| attribute.semantic == MeshAttributeSemantic::Uv).map(|(name, _)| name).min().cloned();
        if name.is_some() {
            for corner in 0..self.halfedges.len() {
                self.halfedges[corner].uv = self.corner_texture(corner as u32)?;
            }
        }
        for &(corner, uv) in rows {
            self.halfedges[corner as usize].uv = uv;
        }
        if let Some(name) = name {
            let values = self.halfedges.iter().map(|edge| semio_framework_value::DslValue::Array(edge.uv.into_iter().map(|value| semio_framework_value::DslValue::float(f64::from(value))).collect())).collect();
            let channel = self.attributes.get_mut(&name).ok_or(MeshKernelError::InvalidHandle)?;
            *channel = MeshAttribute { domain: MeshAttributeDomain::Corner, semantic: MeshAttributeSemantic::Uv, interpolation: MeshAttributeInterpolation::Linear, values, indices: None };
        }
        Ok(())
    }

    /// 🏝️ The islands of the texture channel: faces joined across edges whose two sides carry the same coordinates.
    pub fn uv_islands(&self) -> MeshResult<Vec<Vec<FaceId>>> {
        let mut seen = vec![false; self.faces.len()];
        let mut islands = Vec::new();
        for seed in 0..self.faces.len() {
            if seen[seed] {
                continue;
            }
            seen[seed] = true;
            let mut island = Vec::new();
            let mut stack = vec![seed as u32];
            while let Some(face) = stack.pop() {
                island.push(FaceId(face));
                for corner in self.face_halfedge_ids(FaceId(face))? {
                    let Some(twin) = self.halfedges[corner as usize].twin else { continue };
                    let Some(neighbour) = self.halfedges[twin as usize].face.filter(|&neighbour| !seen[neighbour as usize]) else { continue };
                    let next = |corner: u32| self.halfedges[corner as usize].next;
                    let mut welded = true;
                    for side in [corner, next(corner)] {
                        let held = self.corner_texture(side)?;
                        welded &= [twin, next(twin)].into_iter().any(|opposite| {
                            self.halfedges[opposite as usize].vertex == self.halfedges[side as usize].vertex && self.corner_texture(opposite).is_ok_and(|found| (found[0] - held[0]).abs() < 1e-5 && (found[1] - held[1]).abs() < 1e-5)
                        });
                    }
                    if welded {
                        seen[neighbour as usize] = true;
                        stack.push(neighbour);
                    }
                }
            }
            island.sort_by_key(|face| face.0);
            islands.push(island);
        }
        Ok(islands)
    }

    /// 📽️ The coordinates of the corners of `faces` under a projection, fitted into the unit square with their proportions kept.
    pub fn project_uv(&self, faces: &[FaceId], projection: &UvProjection) -> MeshResult<Vec<(u32, [f32; 2])>> {
        if faces.is_empty() {
            return Err(MeshKernelError::EmptySelection);
        }
        let mut groups: BTreeMap<u32, Vec<(u32, [f32; 2])>> = BTreeMap::new();
        for &face in faces {
            let corners = self.face_halfedge_ids(face)?;
            let points: Vec<Vec3> = corners.iter().map(|&corner| self.vertex_position(VertexId(self.halfedges[corner as usize].vertex))).collect::<MeshResult<_>>()?;
            let (group, coordinates): (u32, Vec<[f32; 2]>) = match projection {
                UvProjection::Planar(view) => (0, points.iter().map(|point| seen(view, *point)).collect::<MeshResult<_>>()?),
                UvProjection::Box => {
                    let normal = self.face_normal(face)?.0;
                    let axis = (0..3).fold(0, |best, axis| if normal[axis].abs() > normal[best].abs() { axis } else { best });
                    let back = normal[axis] < 0.0;
                    let view = UvView::along([UvAxis::X, UvAxis::Y, UvAxis::Z][axis]);
                    let flat = points.iter().map(|point| seen(&view, *point).map(|uv| if back { [-uv[0], uv[1]] } else { uv })).collect::<MeshResult<_>>()?;
                    (axis as u32 * 2 + u32::from(back), flat)
                }
                UvProjection::Cylinder(axis) => {
                    let [along, first, second] = match axis {
                        UvAxis::X => [0, 1, 2],
                        UvAxis::Y => [1, 2, 0],
                        UvAxis::Z => [2, 0, 1],
                    };
                    let mut turn: Vec<f32> = points.iter().map(|point| point.0[second].atan2(point.0[first]) / std::f32::consts::TAU + 0.5).collect();
                    let widest = turn.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                    for value in &mut turn {
                        if widest - *value > 0.5 {
                            *value += 1.0;
                        }
                    }
                    let radius = points.iter().map(|point| point.0[first].hypot(point.0[second])).fold(0.0, f32::max).max(f32::EPSILON);
                    (0, points.iter().zip(turn).map(|(point, turn)| [turn * std::f32::consts::TAU * radius, point.0[along]]).collect())
                }
            };
            groups.entry(group).or_default().extend(corners.into_iter().zip(coordinates));
        }
        let cells = if *projection == UvProjection::Box { [3.0f32, 2.0] } else { [1.0, 1.0] };
        let extent = groups.values().fold(f32::EPSILON, |extent, group| {
            let (low, high) = rectangle(group.iter().map(|(_, uv)| *uv));
            extent.max(high[0] - low[0]).max(high[1] - low[1])
        });
        let scale = if *projection == UvProjection::Box { 0.96 / (cells[0] * extent) } else { 1.0 / extent };
        let mut rows = Vec::new();
        for (group, corners) in groups {
            let (low, _) = rectangle(corners.iter().map(|(_, uv)| *uv));
            let cell = if *projection == UvProjection::Box { [(group % 3) as f32 / cells[0], (group / 3) as f32 / cells[0]] } else { [0.0; 2] };
            rows.extend(corners.into_iter().map(|(corner, uv)| (corner, [cell[0] + (uv[0] - low[0]) * scale, cell[1] + (uv[1] - low[1]) * scale])));
        }
        Ok(rows)
    }

    /// 🪡️ The edges whose two faces meet at more than `degrees`, one half-edge of each.
    pub fn seam_edges_by_angle(&self, degrees: f32) -> MeshResult<Vec<EdgeId>> {
        if !(0.0..180.0).contains(&degrees) {
            return Err(MeshKernelError::InvalidInput("angle-out-of-range".into()));
        }
        let cosine = degrees.to_radians().cos();
        let normals: Vec<Vec3> = (0..self.faces.len()).map(|face| self.face_normal(FaceId(face as u32))).collect::<MeshResult<_>>()?;
        Ok((0..self.halfedges.len())
            .filter_map(|corner| {
                let edge = &self.halfedges[corner];
                let twin = edge.twin.filter(|&twin| (corner as u32) < twin)?;
                let (near, far) = (edge.face?, self.halfedges[twin as usize].face?);
                (normals[near as usize].dot(normals[far as usize]) < cosine - 1e-5).then_some(EdgeId(corner as u32))
            })
            .collect())
    }

    /// 🧲️ The named corners under one transform.
    pub fn transform_uv_corners(&self, corners: &[u32], transform: &UvTransform) -> MeshResult<Vec<(u32, [f32; 2])>> {
        corners.iter().map(|&corner| Ok((corner, transform.apply(self.corner_texture(corner)?)))).collect()
    }

    /// 🔲️ The centre of the rectangle around the named corners.
    pub fn uv_centre(&self, corners: &[u32]) -> MeshResult<[f32; 2]> {
        if corners.is_empty() {
            return Err(MeshKernelError::EmptySelection);
        }
        let points: Vec<[f32; 2]> = corners.iter().map(|&corner| self.corner_texture(corner)).collect::<MeshResult<_>>()?;
        let (low, high) = rectangle(points.into_iter());
        Ok([(low[0] + high[0]) * 0.5, (low[1] + high[1]) * 0.5])
    }

    /// 🧱️ The named corners on the nearest texel corner of a texture `texels` wide.
    pub fn snap_uv_corners(&self, corners: &[u32], texels: u32) -> MeshResult<Vec<(u32, [f32; 2])>> {
        let texels = texels.max(1) as f32;
        corners.iter().map(|&corner| Ok((corner, self.corner_texture(corner)?.map(|value| (value * texels).round() / texels)))).collect()
    }

    /// 📏️ Moves every group so that all line up on one side or centre of their common rectangle.
    pub fn align_uv_groups(&self, groups: &[Vec<u32>], align: UvAlign) -> MeshResult<Vec<(u32, [f32; 2])>> {
        let boxes = self.uv_boxes(groups)?;
        let (low, high) = rectangle(boxes.iter().flat_map(|(low, high)| [*low, *high]));
        let mut rows = Vec::new();
        for (group, (own_low, own_high)) in groups.iter().zip(&boxes) {
            let shift = match align {
                UvAlign::Left => [low[0] - own_low[0], 0.0],
                UvAlign::Right => [high[0] - own_high[0], 0.0],
                UvAlign::Bottom => [0.0, low[1] - own_low[1]],
                UvAlign::Top => [0.0, high[1] - own_high[1]],
                UvAlign::CenterU => [(low[0] + high[0] - own_low[0] - own_high[0]) * 0.5, 0.0],
                UvAlign::CenterV => [0.0, (low[1] + high[1] - own_low[1] - own_high[1]) * 0.5],
            };
            rows.extend(self.transform_uv_corners(group, &UvTransform { translate: shift, ..Default::default() })?);
        }
        Ok(rows)
    }

    /// ↔️ Moves the inner groups along `u` or `v` so that the gaps between neighbours are equal.
    pub fn distribute_uv_groups(&self, groups: &[Vec<u32>], horizontal: bool) -> MeshResult<Vec<(u32, [f32; 2])>> {
        if groups.len() < 3 {
            return Err(MeshKernelError::InvalidInput("distribute-needs-three".into()));
        }
        let axis = usize::from(!horizontal);
        let boxes = self.uv_boxes(groups)?;
        let mut order: Vec<usize> = (0..groups.len()).collect();
        order.sort_by(|&a, &b| (boxes[a].0[axis] + boxes[a].1[axis]).total_cmp(&(boxes[b].0[axis] + boxes[b].1[axis])).then(a.cmp(&b)));
        let used: f32 = boxes.iter().map(|(low, high)| high[axis] - low[axis]).sum();
        let (first, last) = (order[0], order[order.len() - 1]);
        let gap = (boxes[last].1[axis] - boxes[first].0[axis] - used) / (groups.len() - 1) as f32;
        let mut cursor = boxes[first].0[axis];
        let mut rows = Vec::new();
        for index in order {
            let mut translate = [0.0; 2];
            translate[axis] = cursor - boxes[index].0[axis];
            cursor += boxes[index].1[axis] - boxes[index].0[axis] + gap;
            rows.extend(self.transform_uv_corners(&groups[index], &UvTransform { translate, ..Default::default() })?);
        }
        Ok(rows)
    }

    fn uv_boxes(&self, groups: &[Vec<u32>]) -> MeshResult<Vec<([f32; 2], [f32; 2])>> {
        if groups.iter().any(Vec::is_empty) || groups.is_empty() {
            return Err(MeshKernelError::EmptySelection);
        }
        groups.iter().map(|group| Ok(rectangle(group.iter().map(|&corner| self.corner_texture(corner)).collect::<MeshResult<Vec<_>>>()?.into_iter()))).collect()
    }

    /// 🌡️ Per face how much texture it gets against the mesh's average: 1 is even, above 1 is larger, below 1 is squeezed.
    pub fn uv_stretch(&self) -> MeshResult<Vec<f32>> {
        let mut areas = Vec::with_capacity(self.faces.len());
        for face in 0..self.faces.len() {
            let corners = self.face_halfedge_ids(FaceId(face as u32))?;
            let uvs: Vec<[f32; 2]> = corners.iter().map(|&corner| self.corner_texture(corner)).collect::<MeshResult<_>>()?;
            let points: Vec<Vec3> = corners.iter().map(|&corner| self.vertex_position(VertexId(self.halfedges[corner as usize].vertex))).collect::<MeshResult<_>>()?;
            let textured = (0..uvs.len()).map(|index| {
                let (a, b) = (uvs[index], uvs[(index + 1) % uvs.len()]);
                a[0] * b[1] - a[1] * b[0]
            });
            let world = (1..points.len().saturating_sub(1)).fold(Vec3::ZERO, |sum, index| sum.add(points[index].sub(points[0]).cross(points[index + 1].sub(points[0]))));
            areas.push((textured.sum::<f32>().abs() * 0.5, world.length() * 0.5));
        }
        let (textured, world) = areas.iter().fold((0.0f32, 0.0f32), |sum, area| (sum.0 + area.0, sum.1 + area.1));
        let average = if world > 0.0 { textured / world } else { 0.0 };
        Ok(areas.into_iter().map(|(textured, world)| if world > 0.0 && average > 0.0 { textured / world / average } else { 1.0 }).collect())
    }

    /// 🧷️ The corners of `faces`, or every corner that sits on one of `vertices`.
    pub fn uv_corners_of(&self, faces: &BTreeSet<u32>, vertices: &BTreeSet<u32>) -> Vec<u32> {
        (0..self.halfedges.len() as u32)
            .filter(|&corner| {
                let edge = &self.halfedges[corner as usize];
                edge.face.is_some_and(|face| faces.contains(&face)) || vertices.contains(&edge.vertex)
            })
            .collect()
    }
}

/// 👁️ Where a point lands in a view.
fn seen(view: &UvView, point: Vec3) -> MeshResult<[f32; 2]> {
    let (right, up) = (Vec3(view.right), Vec3(view.up));
    let relative = point.sub(Vec3(view.eye));
    let flat = [relative.dot(right), relative.dot(up)];
    let Some(fov) = view.fov else { return Ok(flat) };
    let depth = relative.dot(up.cross(right));
    if depth <= 1e-5 {
        return Err(MeshKernelError::InvalidInput("projection-behind-camera".into()));
    }
    let focal = 1.0 / (fov.to_radians() * 0.5).tan();
    Ok([flat[0] / depth * focal, flat[1] / depth * focal])
}
