//! 📦️ Empty maximal spaces of an all box container, the exact free-space model of box packing.

use crate::math::Aabb;
use crate::shape::EPS;

/// 🕳️ Every maximal empty box of one container. Coordinates are inflated: a part of size `d`
/// occupies `d + clearance`, so touching inflated boxes keep the clearance.
#[derive(Clone, Debug)]
pub struct Spaces {
    pub free: Vec<Aabb>,
    bounds: Aabb,
    smallest: f64,
}

fn contains(a: &Aabb, b: &Aabb) -> bool {
    (0..3).all(|i| a.min[i] <= b.min[i] + EPS && a.max[i] >= b.max[i] - EPS)
}

impl Spaces {
    /// 🆕️ An empty container; spaces thinner than `smallest` are not kept.
    #[inline]
    pub fn new(bounds: Aabb, smallest: f64) -> Self {
        Self { free: vec![bounds], bounds, smallest }
    }

    /// 🫙️ The whole container.
    #[inline]
    pub fn bounds(&self) -> &Aabb {
        &self.bounds
    }

    /// 🧱️ Removes an occupied inflated box from the free spaces.
    pub fn occupy(&mut self, taken: &Aabb) {
        let mut pieces = Vec::new();
        let smallest = self.smallest - EPS;
        self.free.retain(|space| {
            if !space.overlaps(taken, EPS) {
                return true;
            }
            for axis in 0..3 {
                if taken.min[axis] - space.min[axis] >= smallest {
                    let mut piece = *space;
                    piece.max[axis] = taken.min[axis];
                    pieces.push(piece);
                }
                if space.max[axis] - taken.max[axis] >= smallest {
                    let mut piece = *space;
                    piece.min[axis] = taken.max[axis];
                    pieces.push(piece);
                }
            }
            false
        });
        let near: Vec<Aabb> = self.free.iter().filter(|s| (0..3).all(|i| s.min[i] <= taken.max[i] + EPS && s.max[i] >= taken.min[i] - EPS)).copied().collect();
        self.free.reserve(pieces.len());
        for (i, piece) in pieces.iter().enumerate() {
            let redundant = near.iter().any(|s| contains(s, piece)) || pieces.iter().enumerate().any(|(j, other)| j != i && contains(other, piece) && (j < i || !contains(piece, other)));
            if !redundant {
                self.free.push(*piece);
            }
        }
    }
}
