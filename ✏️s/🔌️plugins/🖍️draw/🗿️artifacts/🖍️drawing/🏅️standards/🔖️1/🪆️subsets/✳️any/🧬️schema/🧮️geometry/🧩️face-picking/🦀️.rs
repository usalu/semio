//! 🧩️ The shape builder's picking: the face under a point, the faces a drag runs through and what the drag does with them; twin of `🟦️.ts`.

/// 💍️ The closed contours of one face; holes follow the even-odd rule.
pub type Rings = Vec<Vec<[f64; 2]>>;

const SAMPLE_CAPACITY: f64 = 4096.0;

/// 🖐️ What a drag does with the faces it met.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceAction {
    Unite,
    Remove,
}

/// 🎁️ The result of one drag: the faces, the action, the shape whose style the united face takes and the shapes that lose those faces, bottom first.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub faces: Vec<usize>,
    pub action: FaceAction,
    pub owner: usize,
    pub touched: Vec<usize>,
}

/// 🔺️ Whether `point` lies on the filled side of the rings.
pub fn holds(rings: &Rings, point: [f64; 2]) -> bool {
    let mut inside = false;
    for ring in rings {
        let mut previous = ring.len().wrapping_sub(1);
        for at in 0..ring.len() {
            let ([xi, yi], [xj, yj]) = (ring[at], ring[previous]);
            if (yi > point[1]) != (yj > point[1]) && point[0] < (xj - xi) * (point[1] - yi) / (yj - yi) + xi {
                inside = !inside;
            }
            previous = at;
        }
    }
    inside
}

/// 👆️ The first face under `point`, `None` beside every face.
pub fn face_at(faces: &[Rings], point: [f64; 2]) -> Option<usize> {
    faces.iter().position(|rings| holds(rings, point))
}

/// 🖱️ The faces a drag runs through, each once, in the order first met; the trail is sampled every `spacing` units.
pub fn faces_along(faces: &[Rings], trail: &[[f64; 2]], spacing: f64) -> Vec<usize> {
    let mut met = Vec::new();
    let trail: Vec<[f64; 2]> = trail.iter().copied().filter(|point| point.iter().all(|value| value.is_finite())).collect();
    for (at, from) in trail.iter().enumerate() {
        let to = *trail.get(at + 1).unwrap_or(from);
        let steps = if spacing > 0.0 { (((to[0] - from[0]) * (to[0] - from[0]) + (to[1] - from[1]) * (to[1] - from[1])).sqrt() / spacing).ceil().clamp(1.0, SAMPLE_CAPACITY) as usize } else { 1 };
        for step in 0..steps {
            let part = step as f64 / steps as f64;
            if let Some(face) = face_at(faces, [from[0] + (to[0] - from[0]) * part, from[1] + (to[1] - from[1]) * part]) {
                if !met.contains(&face) {
                    met.push(face);
                }
            }
        }
    }
    met
}

/// 🎁️ Resolves a drag over faces whose `members` list the covering shapes; `alternate` removes, `None` met no face.
pub fn pick(faces: &[Rings], members: &[Vec<usize>], trail: &[[f64; 2]], spacing: f64, alternate: bool) -> Option<Pick> {
    let met = faces_along(faces, trail, spacing);
    let owner = *members.get(*met.first()?)?.iter().max()?;
    let mut touched: Vec<usize> = met.iter().filter_map(|&face| members.get(face)).flatten().copied().collect();
    touched.sort_unstable();
    touched.dedup();
    Some(Pick { faces: met, action: if alternate { FaceAction::Remove } else { FaceAction::Unite }, owner, touched })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
