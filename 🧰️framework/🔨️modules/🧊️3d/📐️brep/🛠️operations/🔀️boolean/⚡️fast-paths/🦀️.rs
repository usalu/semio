//! ⚡️ Fast paths, stepped: whole spheres, disjoint and contained operands and the exact box answer, screened one face or one
//! point test per unit before the general engine runs. See [`super`].

use super::*;
use semio_framework_3d_brep_construction::staged::Rung;

// #region 🔖️Screen
/// 📏️ The relative difference under which a six-faced solid's volume is its bounding box's volume.
const BOX_VOLUME_MATCH: f64 = 1e-9;

/// 🧭️ What the next unit of a [`ScreenState`] does.
enum Screen {
    Bounds(usize, usize),
    Spheres,
    Separation,
    Inside(usize, Containment),
    Cavity(Containment),
    Volume(usize, usize),
    Box,
}

/// ⚡️ The screening of `a op b` before the general engine: bounds per face, then two whole spheres, disjoint operands,
/// containment proven by [`Containment`] (the box test only decides whether the proof is worth running) and two genuine axis
/// boxes. Every answer that is an operand is a deep copy of it, never its own faces in a second shell.
///
/// 🕳️ A tool strictly inside the target cuts a cavity: the tool's faces become an inner shell wound inward (every face
/// flipped), so the void's signed volume opposes the outer shell's.
///
/// 🔀 When both operands are axis boxes (6 faces, volume matching their bounds), the intersection is the common box, and the
/// union is one only when the boxes agree on two axis intervals ([`boxes_union_is_a_box`]); anything else is the engine's.
pub(crate) struct ScreenState {
    solids: [SolidId; 2],
    op: BooleanOp,
    tol: f64,
    faces: [Vec<FaceId>; 2],
    bounds: [Option<AxisAlignedBox>; 2],
    volume: f64,
    done: usize,
    total: usize,
    screen: Screen,
}

impl ScreenState {
    /// 🎟️ Plans the screening; nothing is measured yet.
    pub(super) fn new(body: &Body, a: SolidId, b: SolidId, op: BooleanOp, tol: f64) -> Self {
        let faces = [body.solid_faces(a), body.solid_faces(b)];
        let total = faces[0].len() + faces[1].len() + 2;
        Self { solids: [a, b], op, tol, faces, bounds: [None, None], volume: 0.0, done: 0, total, screen: Screen::Bounds(0, 0) }
    }

    /// 📈 Units run and units known so far; `done` never decreases, `total` grows until the last unit settles it to `done`.
    pub(super) fn progress(&self) -> (usize, usize) {
        (self.done, self.total)
    }

    /// ⏱️ One unit. `Some(Ok(Some(solid)))`: answered; `Some(Ok(None))`: the general engine is owed.
    pub(super) fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Option<Result<Option<SolidId>, KernelError>> {
        let verdict = self.unit(body, rec).transpose();
        self.done += 1;
        self.total = if verdict.is_some() { self.done } else { self.total.max(self.done + 1) };
        verdict
    }

    /// 🪜️ Releases at most one buffer and returns `true` once a call finds none left.
    pub(super) fn close(&mut self) -> bool {
        if let Screen::Inside(_, containment) | Screen::Cavity(containment) = &mut self.screen {
            if !containment.close() {
                return false;
            }
        }
        !self.faces.release()
    }

    /// `Ok(None)` means more units remain; `Ok(Some(answer))` ends the screening.
    fn unit(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<Option<Option<SolidId>>, KernelError> {
        let [a, b] = self.solids;
        let tol = self.tol;
        match &mut self.screen {
            Screen::Bounds(side, index) => {
                let (side, index) = (*side, *index);
                self.screen = self.bound(body, side, index)?;
                Ok(None)
            }
            Screen::Spheres => {
                if let Some(solid) = whole_sphere_fast_path(body, a, b, self.op, tol, rec)? {
                    return Ok(Some(Some(solid)));
                }
                if !self.bounds.iter().flatten().all(aabb_finite) {
                    return Ok(Some(None));
                }
                self.screen = Screen::Separation;
                Ok(None)
            }
            Screen::Separation => {
                let (bb_a, bb_b) = self.boxes()?;
                if aabb_gap(&bb_a, &bb_b) >= tol {
                    return Ok(Some(Some(apart(body, (a, b), self.op, rec)?)));
                }
                if aabb_contains(&bb_b, &bb_a, tol) {
                    self.screen = Screen::Inside(0, Containment::new(body, a, b, tol, false));
                } else if aabb_contains(&bb_a, &bb_b, tol) {
                    self.screen = Screen::Inside(1, Containment::new(body, b, a, tol, false));
                } else {
                    return Ok(self.boxes_start());
                }
                Ok(None)
            }
            Screen::Inside(side, containment) => {
                let side = *side;
                let Some(held) = containment.advance(body) else { return Ok(None) };
                if !held? {
                    let (bb_a, bb_b) = self.boxes()?;
                    if side == 0 && aabb_contains(&bb_a, &bb_b, tol) {
                        self.screen = Screen::Inside(1, Containment::new(body, b, a, tol, false));
                        return Ok(None);
                    }
                    return Ok(self.boxes_start());
                }
                if side == 0 {
                    return match self.op {
                        BooleanOp::Unite => Ok(Some(Some(copy_solid(body, b, rec)?))),
                        BooleanOp::Intersect => Ok(Some(Some(copy_solid(body, a, rec)?))),
                        BooleanOp::Cut => Err(KernelError::Boolean(BooleanError::EmptyResult)),
                    };
                }
                match self.op {
                    BooleanOp::Unite => Ok(Some(Some(copy_solid(body, a, rec)?))),
                    BooleanOp::Intersect => Ok(Some(Some(copy_solid(body, b, rec)?))),
                    BooleanOp::Cut if is_single_shell(body, a) && is_single_shell(body, b) => {
                        self.screen = Screen::Cavity(Containment::new(body, b, a, tol, true));
                        Ok(None)
                    }
                    BooleanOp::Cut => Ok(Some(None)),
                }
            }
            Screen::Cavity(containment) => {
                let Some(held) = containment.advance(body) else { return Ok(None) };
                if !held? {
                    return Ok(Some(None));
                }
                let outer = detached_copy_of_outer_faces(body, a, rec)?;
                let inner = detached_copy_of_outer_faces(body, b, rec)?;
                for &face in &inner {
                    flip_face(body, face);
                }
                Ok(Some(Some(solid_from_outer_faces(body, outer, vec![inner], rec)?)))
            }
            Screen::Volume(side, index) => {
                let (side, index) = (*side, *index);
                let bounds = self.bounds[side].as_ref().map_or(0.0, aabb_volume);
                if !(bounds.is_finite() && bounds > 0.0) {
                    return Ok(Some(None));
                }
                self.volume += face_volume_contribution(body, self.faces[side][index], 1e-6)?;
                if index + 1 < self.faces[side].len() {
                    self.screen = Screen::Volume(side, index + 1);
                    return Ok(None);
                }
                if (std::mem::take(&mut self.volume).abs() - bounds).abs() > bounds * BOX_VOLUME_MATCH {
                    return Ok(Some(None));
                }
                self.screen = if side == 0 { Screen::Volume(1, 0) } else { Screen::Box };
                Ok(None)
            }
            Screen::Box => {
                let (bb_a, bb_b) = self.boxes()?;
                Ok(Some(box_answer(body, (&bb_a, &bb_b), self.op, tol, rec)?))
            }
        }
    }

    /// 📦️ Grows the bounds of one operand by one face; an operand that is one whole sphere is bounded at once.
    fn bound(&mut self, body: &Body, side: usize, index: usize) -> Result<Screen, KernelError> {
        let Some(&face) = self.faces[side].get(index) else { return Err(KernelError::MissingEntity("solid has no faces".into())) };
        let sphere = if index == 0 { full_sphere_bounds(body, self.solids[side]) } else { None };
        let whole = sphere.is_some();
        if let Some(next) = match sphere {
            Some(sphere) => Some(sphere),
            None => face_axis_bounds(body, face)?,
        } {
            self.bounds[side] = Some(self.bounds[side].map_or(next, |bounds| aabb_union(&bounds, &next)));
        }
        if !whole && index + 1 < self.faces[side].len() {
            return Ok(Screen::Bounds(side, index + 1));
        }
        if self.bounds[side].is_none() {
            return Err(KernelError::InvalidInput("solid has no geometry samples".into()));
        }
        Ok(if side == 0 { Screen::Bounds(1, 0) } else { Screen::Spheres })
    }

    fn boxes(&self) -> Result<(AxisAlignedBox, AxisAlignedBox), KernelError> {
        match self.bounds {
            [Some(a), Some(b)] => Ok((a, b)),
            _ => Err(KernelError::Operation("boolean screening lost its bounds".into())),
        }
    }

    /// 📦️ Starts the box test when both operands can be boxes under this operation, otherwise ends the screening.
    fn boxes_start(&mut self) -> Option<Option<SolidId>> {
        if self.op == BooleanOp::Cut || self.faces.iter().any(|faces| faces.len() != 6) {
            return Some(None);
        }
        self.total += 13;
        self.screen = Screen::Volume(0, 0);
        None
    }
}

/// ♾️ [`ScreenState`] driven to its verdict: the answered solid, or `None` when the general engine is owed.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn screen(body: &mut Body, a: SolidId, b: SolidId, op: BooleanOp, tol: f64, rec: &mut OpRecorder) -> Result<Option<SolidId>, KernelError> {
    let mut state = ScreenState::new(body, a, b, op, tol);
    loop {
        if let Some(verdict) = state.advance(body, rec) {
            return verdict;
        }
    }
}
// #endregion 🔖️Screen

// #region 🔖️Answers
/// ↔️ The answer for operands with a gap between their bounds.
fn apart(body: &mut Body, (a, b): (SolidId, SolidId), op: BooleanOp, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    match op {
        BooleanOp::Unite => {
            let (mut outer, mut inners) = detached_copy_of_shells(body, a, rec)?;
            let (other_outer, other_inners) = detached_copy_of_shells(body, b, rec)?;
            outer.extend(other_outer);
            inners.extend(other_inners);
            solid_from_outer_faces(body, outer, inners, rec)
        }
        BooleanOp::Cut => copy_solid(body, a, rec),
        BooleanOp::Intersect => Err(KernelError::Boolean(BooleanError::EmptyResult)),
    }
}

/// 🐚️ Whether `solid` has no void shell, so its outer faces are its whole boundary.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn is_single_shell(body: &Body, solid: SolidId) -> bool {
    body.solids.get(solid).is_some_and(|solid| solid.inners.is_empty())
}

/// 📦️ The union or intersection of two genuine axis boxes, `None` for a union that is not a box. The result is moved to its
/// own minimum corner, since [`make_box`] builds at the origin.
fn box_answer(body: &mut Body, (bb_a, bb_b): (&AxisAlignedBox, &AxisAlignedBox), op: BooleanOp, tol: f64, rec: &mut OpRecorder) -> Result<Option<SolidId>, KernelError> {
    let target = match op {
        BooleanOp::Unite => {
            if !boxes_union_is_a_box(bb_a, bb_b, tol) {
                return Ok(None);
            }
            aabb_union(bb_a, bb_b)
        }
        BooleanOp::Intersect => {
            let Some(inter) = aabb_intersection(bb_a, bb_b) else {
                return Err(KernelError::Boolean(BooleanError::EmptyResult));
            };
            let (w, d, h) = aabb_dims(&inter);
            if w <= tol || d <= tol || h <= tol {
                return Err(KernelError::Boolean(BooleanError::EmptyResult));
            }
            inter
        }
        BooleanOp::Cut => return Ok(None),
    };
    let (w, d, h) = aabb_dims(&target);
    let built = make_box(body, w, d, h, rec)?;
    let origin = Vec3::new(target.min.x, target.min.y, target.min.z);
    if origin.norm_sq() <= 0.0 {
        return Ok(Some(built));
    }
    Ok(Some(transform_solid(body, built, &Affine3::translation(origin), rec)?))
}

/// 🔀 `true` when two axis boxes' union is itself an axis box: they must coincide on two of the
/// three axis intervals and overlap or abut along the remaining one. Any other configuration
/// unions into a non-box (L, cross, or two disjoint lumps).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn boxes_union_is_a_box(a: &AxisAlignedBox, b: &AxisAlignedBox, tol: f64) -> bool {
    let spans = [(a.min.x, a.max.x, b.min.x, b.max.x), (a.min.y, a.max.y, b.min.y, b.max.y), (a.min.z, a.max.z, b.min.z, b.max.z)];
    let mut extended = 0usize;
    for (a0, a1, b0, b1) in spans {
        if (a0 - b0).abs() <= tol && (a1 - b1).abs() <= tol {
            continue;
        }
        if gap_1d(a0, a1, b0, b1) > tol {
            return false;
        }
        extended += 1;
    }
    extended <= 1
}
// #endregion 🔖️Answers
