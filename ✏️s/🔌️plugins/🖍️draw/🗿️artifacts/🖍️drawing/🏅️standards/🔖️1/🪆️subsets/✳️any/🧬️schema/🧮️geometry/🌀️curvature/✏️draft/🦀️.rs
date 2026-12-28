//! ✏️ The curvature draft under presses, drags and releases: place, move, toggle a corner and close; twin of `🟦️.ts`.

use super::{curvature_hit, curvature_preview, CurvaturePoint, CURVATURE_CAPACITY};
use semio_s_artifact_draw_drawing_model::PathSegment;

/// 🖱️ The held point: where the press was, whether it has been dragged and whether a release in place closes the path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurvatureHold {
    pub index: usize,
    pub origin: [f64; 2],
    pub moved: bool,
    pub closes: bool,
}

/// 📝️ The points clicked so far and the one under the button.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvatureDraftState {
    pub points: Vec<CurvaturePoint>,
    pub held: Option<CurvatureHold>,
}

impl CurvatureDraftState {
    /// 👇️ A press at `at`: on a point it holds it (`corner` toggles it), elsewhere it places one. A press on the first
    /// of several points closes the path if released in place.
    pub fn press(&mut self, at: [f64; 2], tolerance: f64, corner: bool) {
        if !at.iter().all(|value| value.is_finite()) {
            return;
        }
        let (index, closes) = match curvature_hit(&self.points, at, tolerance) {
            Some(index) => {
                if corner {
                    self.points[index].corner = !self.points[index].corner;
                }
                (index, !corner && index == 0 && self.points.len() > 1)
            }
            None if self.points.len() < CURVATURE_CAPACITY => {
                self.points.push(CurvaturePoint { point: at, corner });
                (self.points.len() - 1, false)
            }
            None => return,
        };
        self.held = Some(CurvatureHold { index, origin: at, moved: false, closes });
    }

    /// ↔️ Moves the held point once the pointer has left the press by `threshold`.
    pub fn drag(&mut self, to: [f64; 2], threshold: f64) {
        let Some(held) = self.held.as_mut() else { return };
        if to.iter().all(|value| value.is_finite()) && (held.moved || (to[0] - held.origin[0]).hypot(to[1] - held.origin[1]) >= threshold) {
            held.moved = true;
            if let Some(point) = self.points.get_mut(held.index) {
                point.point = to;
            }
        }
    }

    /// 🔁️ Whether releasing now closes the path.
    pub fn closing(&self) -> bool {
        self.held.is_some_and(|held| held.closes && !held.moved)
    }

    /// 👆️ Lets the held point go; whether that closes the path.
    pub fn release(&mut self) -> bool {
        let closing = self.closing();
        self.held = None;
        closing
    }

    /// 🔙️ Removes the last point; whether a draft stays.
    pub fn remove_last(&mut self) -> bool {
        self.held = None;
        self.points.pop();
        !self.points.is_empty()
    }

    /// 👁️ The path to paint: up to `pointer` while no point is held, closed while closing.
    pub fn path(&self, pointer: Option<[f64; 2]>) -> Vec<PathSegment> {
        let closed = self.closing();
        curvature_preview(&self.points, pointer.filter(|_| self.held.is_none() && !closed), closed).segments
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
