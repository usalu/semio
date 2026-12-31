//! 🥇️ Ranking and judging of seed pairs: parallax after removing the relative rotation, planarity and the depth a solved pair really shows. See [`super`].

use super::*;

/// 🔢️ Matches a pair is weighed with, taken evenly over its whole list: enough for a median and a homography.
const SEED_RANK_SAMPLES: usize = 64;

/// 📐️ Parallax from which a wider baseline is no better a seed; wider pairs share ever fewer matches.
const SEED_PARALLAX_SATURATION_RAD: f64 = 10.0 * std::f64::consts::PI / 180.0;

/// 📐️ Parallax assumed for a pair without a verified rotation.
const SEED_UNKNOWN_PARALLAX_RAD: f64 = 3.0 * std::f64::consts::PI / 180.0;

/// ⚖️ Smallest parallax weight, so that pairs without any still rank by their matches.
const SEED_PARALLAX_FLOOR: f64 = 0.02;

/// 🎲️ Homographies drawn per pair; a plane explains nearly every draw, so few find it.
const SEED_HOMOGRAPHY_HYPOTHESES: u64 = 32;

/// 🧱️ Share of the matches one homography explains from which the pair counts as planar, and what then remains of its score.
const SEED_PLANAR_SHARE: f64 = 0.9;
const SEED_PLANAR_WEIGHT: f64 = 0.25;

/// 🧱️ Largest share of `rays` (normalized image coordinates) one homography explains within `tolerance`.
fn homography_share(rays: &[([f64; 3], [f64; 3])], tolerance: f64, seed: u64) -> f64 {
    if rays.len() < 8 {
        return 0.0;
    }
    let mut best = 0usize;
    for draw in 0..SEED_HOMOGRAPHY_HYPOTHESES {
        let mut rng = Rng::from_seed(seed ^ draw.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut design = MatD::zeros(8, 8);
        let mut right = vec![0.0; 8];
        for (row, index) in rng.sample_without_replacement(rays.len(), 4).into_iter().enumerate() {
            let ([x, y, _], [u, v, _]) = rays[index];
            for (offset, target) in [(0usize, u), (1, v)] {
                let line = 2 * row + offset;
                design.set(line, 3 * offset, x);
                design.set(line, 3 * offset + 1, y);
                design.set(line, 3 * offset + 2, 1.0);
                design.set(line, 6, -target * x);
                design.set(line, 7, -target * y);
                right[line] = target;
            }
        }
        let Some(h) = design.lu_solve(&VecD::from_vec(right)) else { continue };
        let inliers = rays
            .iter()
            .filter(|([x, y, _], [u, v, _])| {
                let w = h.get(6) * x + h.get(7) * y + 1.0;
                w.abs() > 1e-9 && ((h.get(0) * x + h.get(1) * y + h.get(2)) / w - u).hypot((h.get(3) * x + h.get(4) * y + h.get(5)) / w - v) <= tolerance
            })
            .count();
        best = best.max(inliers);
    }
    best as f64 / rays.len() as f64
}

impl IncrementalSfm {
    /// 🥇️ How good a seed the verified pair `(a, b)` is: its matches, weighted by the parallax that remains once
    /// `rotation` (from `a` to `b`) is removed, and lowered when one homography explains them at a small parallax.
    pub fn rank_seed_pair(&self, a: usize, b: usize, matches: &[Match], rotation: Option<So3>) -> f64 {
        if matches.len() < 8 {
            return 0.0;
        }
        let rays: Vec<([f64; 3], [f64; 3])> = evenly(matches.len(), SEED_RANK_SAMPLES)
            .map(|index| (self.intrinsics[a].unproject_ray(self.obs_px(a, matches[index].a)), self.intrinsics[b].unproject_ray(self.obs_px(b, matches[index].b))))
            .collect();
        let parallax = rotation.map_or(SEED_UNKNOWN_PARALLAX_RAD, |rotation| {
            let mut angles: Vec<f64> = rays.iter().map(|&(first, second)| dot3(normalize3(rotation.act(first)), normalize3(second)).clamp(-1.0, 1.0).acos()).collect();
            let middle = angles.len() / 2;
            *angles.select_nth_unstable_by(middle, f64::total_cmp).1
        });
        let tolerance = self.cfg.ransac_threshold_px / self.intrinsics[b].fx.max(1.0);
        let planar = parallax < SEED_PARALLAX_SATURATION_RAD && homography_share(&rays, tolerance, (a as u64) << 32 ^ b as u64) >= SEED_PLANAR_SHARE;
        matches.len() as f64 * (parallax / SEED_PARALLAX_SATURATION_RAD).clamp(SEED_PARALLAX_FLOOR, 1.0) * if planar { SEED_PLANAR_WEIGHT } else { 1.0 }
    }

    /// ⚖️ Of a solved pair's correspondences: how many triangulate in front of both cameras within twice the RANSAC
    /// threshold, and the median angle between their two viewing rays.
    pub(super) fn judge_seed(&self, a: usize, b: usize, correspondences: &[([f64; 2], [f64; 2])]) -> (usize, f64) {
        let (Some(first), Some(second)) = (self.pose_of(a), self.pose_of(b)) else { return (0, 0.0) };
        let views = [(first, self.intrinsics[a]), (second, self.intrinsics[b])];
        let limit = 2.0 * self.cfg.ransac_threshold_px;
        let mut angles: Vec<f64> = correspondences
            .iter()
            .filter_map(|&(left, right)| {
                let point = triangulate_dlt(&views, &[left, right])?;
                let fits = |view: usize, pixel: [f64; 2]| reproject(&views[view].1, &views[view].0, point).is_some_and(|predicted| (predicted[0] - pixel[0]).hypot(predicted[1] - pixel[1]) <= limit);
                (fits(0, left) && fits(1, right)).then(|| triangulation_angle(&first, &second, point))
            })
            .collect();
        if angles.is_empty() {
            return (0, 0.0);
        }
        let middle = angles.len() / 2;
        let median = *angles.select_nth_unstable_by(middle, f64::total_cmp).1;
        (angles.len(), median)
    }
}
