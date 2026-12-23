//! ⏱️ The one surface/surface intersection, run one bounded unit at a time. See [`super`].

use super::*;

/// 📈 Units of one intersection: `done` rises by one per unit, `total` is the part known so far and is only revised upward, and the two are equal once the result is returned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntersectionProgress {
    pub done: usize,
    pub total: usize,
    pub phase: &'static str,
}

#[derive(Clone, Copy)]
enum Stage {
    Case,
    WindowA,
    WindowB,
    Grid,
    Seeds(usize),
    Trace,
    Fit,
    Ended,
}

/// 🏄 A resumable [`intersect_surface_surface`]. It owns copies of both supports and every intermediate.
///
/// One [`SurfaceIntersection::advance`] is one of: the exact case of an analytic pair (constant); one 33² window scan; both 10×10 seed grids;
/// one seed row (100 cell pairs × 30 Newton steps); at most 64 covered seeds plus one marched branch (≤ 2 × 400 steps); one fit round of one branch.
/// To cancel, call [`SurfaceIntersection::cancel`] or simply stop advancing, then call [`SurfaceIntersection::close`] until it returns `true`.
pub struct SurfaceIntersection {
    a: Option<Surface>,
    b: Option<Surface>,
    tol: f64,
    mirrored: bool,
    stage: Stage,
    marching: Marching,
    done: usize,
    total: usize,
}

impl SurfaceIntersection {
    /// 🏄 Retains the pair; no intersection work runs yet.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn new(a: &Surface, b: &Surface, tol: f64) -> Self {
        Self { a: Some(a.clone()), b: Some(b.clone()), tol, mirrored: false, stage: Stage::Case, marching: Marching::default(), done: 0, total: 1 }
    }

    /// 📈 Progress right now.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn progress(&self) -> IntersectionProgress {
        let phase = match self.stage {
            Stage::Case => "intersect.case",
            Stage::WindowA | Stage::WindowB => "intersect.window",
            Stage::Grid | Stage::Seeds(_) => "intersect.seed",
            Stage::Trace => "intersect.trace",
            Stage::Fit => "intersect.fit",
            Stage::Ended => "intersect.ended",
        };
        IntersectionProgress { done: self.done, total: self.total, phase }
    }

    /// ⏱️ Runs the next unit: `None` while work remains, then the result exactly once. Advancing an ended or cancelled intersection is an error.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn advance(&mut self) -> Option<Result<Vec<IntCurve>, IntersectError>> {
        let (false, Some(a), Some(b)) = (matches!(self.stage, Stage::Ended), self.a.as_ref(), self.b.as_ref()) else {
            return Some(Err(IntersectError::Unresolved("surface intersection advanced after it ended".into())));
        };
        let tol = self.tol;
        let (next, remaining) = match self.stage {
            Stage::Case | Stage::Ended => match case_of(a, b, tol) {
                Err(error) => return Some(self.end(Err(error))),
                Ok((Branches::Exact(curves), mirrored)) => {
                    self.mirrored = mirrored;
                    return Some(self.end(Ok(curves)));
                }
                Ok((Branches::March(first, second), mirrored)) => {
                    self.mirrored = mirrored;
                    self.a = Some(first);
                    self.b = Some(second);
                    (Stage::WindowA, SEED_ROWS + 3)
                }
            },
            Stage::WindowA => {
                self.marching.window_a(a, b);
                (Stage::WindowB, SEED_ROWS + 2)
            }
            Stage::WindowB => {
                self.marching.window_b(a, b);
                (Stage::Grid, SEED_ROWS + 1)
            }
            Stage::Grid => {
                self.marching.grid(a, b, tol);
                (Stage::Seeds(0), SEED_ROWS)
            }
            Stage::Seeds(row) => {
                self.marching.seed_row(row, a, b, tol);
                let rows = SEED_ROWS - row - 1;
                let next = if rows > 0 { Stage::Seeds(row + 1) } else { Stage::Trace };
                (next, rows + usize::from(self.marching.seeds_left()))
            }
            Stage::Trace => {
                self.marching.trace(a, b, tol);
                if self.marching.seeds_left() {
                    (Stage::Trace, 1)
                } else {
                    (Stage::Fit, self.marching.fits_left())
                }
            }
            Stage::Fit => {
                self.marching.fit(a, b, tol);
                (Stage::Fit, self.marching.fits_left())
            }
        };
        if remaining == 0 {
            let result = self.marching.finish();
            return Some(self.end(result));
        }
        self.stage = next;
        self.done += 1;
        self.total = self.total.max(self.done + remaining);
        None
    }

    /// 🚫️ Marks the intersection cancelled; nothing is allocated or released here.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn cancel(&mut self) {
        self.stage = Stage::Ended;
    }

    /// 🧹 Ends the intersection and releases one owned buffer per call; `true` once nothing is held.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn close(&mut self) -> bool {
        self.cancel();
        self.marching.close() && self.a.take().is_none() && self.b.take().is_none()
    }

    /// 🏁 Counts the last unit and hands the result out in the caller's support order.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn end(&mut self, result: Result<Vec<IntCurve>, IntersectError>) -> Result<Vec<IntCurve>, IntersectError> {
        self.stage = Stage::Ended;
        self.done += 1;
        self.total = self.done;
        if self.mirrored {
            result.map(swap_ab)
        } else {
            result
        }
    }
}
