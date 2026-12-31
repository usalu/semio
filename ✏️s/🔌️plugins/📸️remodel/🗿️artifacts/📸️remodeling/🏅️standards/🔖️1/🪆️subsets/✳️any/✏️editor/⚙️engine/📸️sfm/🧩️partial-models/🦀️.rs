//! 🧩️ Models that share tracks but no camera: the robust similarity between them, their union and the removal of a camera. See [`super`].

use super::*;

/// 🔢️ Common points a similarity is sought over at most, taken evenly.
const MERGE_POINTS: usize = 512;

/// 🔢️ Common points a merge needs to agree on, and the share of all common points they must be.
const MIN_MERGE_POINTS: usize = 6;
const MIN_MERGE_SHARE: f64 = 0.3;

/// 🎲️ Three-point similarity hypotheses drawn in all, and per bounded unit.
const MERGE_HYPOTHESES: u64 = 256;
const MERGE_HYPOTHESES_PER_CALL: u64 = 8;

/// 🎯️ How far a merged point may sit from the kept model's one, in RANSAC thresholds seen from the camera nearest to it.
const MERGE_TOLERANCE_FACTOR: f64 = 4.0;

/// 📦️ A model set aside while another one is built beside it.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct Part {
    pub(super) cameras: Vec<(usize, CameraPose)>,
    pub(super) points: std::collections::BTreeMap<usize, [f64; 3]>,
}

/// 🤝️ Resumable RANSAC for the similarity that maps `source` onto `target`, pair by pair within its tolerance.
/// <https://en.wikipedia.org/wiki/Random_sample_consensus>
#[derive(semio_framework_value::RetireOwned)]
pub struct SimilaritySearch {
    source: Vec<[f64; 3]>,
    target: Vec<[f64; 3]>,
    tolerances: Vec<f64>,
    drawn: u64,
    best: Option<(f64, So3, [f64; 3], usize)>,
}

impl SimilaritySearch {
    /// 🆕️ A search over equally long lists of paired points and their tolerances.
    pub fn new(source: Vec<[f64; 3]>, target: Vec<[f64; 3]>, tolerances: Vec<f64>) -> Self {
        assert!(source.len() == target.len() && source.len() == tolerances.len(), "one target and one tolerance per source point");
        Self { source, target, tolerances, drawn: 0, best: None }
    }

    fn inliers(&self, similarity: &Sim3) -> Vec<usize> {
        (0..self.source.len()).filter(|&index| norm3(sub3(similarity.act(self.source[index]), self.target[index])) <= self.tolerances[index]).collect()
    }

    fn fit(&self, indices: &[usize]) -> Option<Sim3> {
        let source: Vec<[f64; 3]> = indices.iter().map(|&index| self.source[index]).collect();
        let target: Vec<[f64; 3]> = indices.iter().map(|&index| self.target[index]).collect();
        umeyama(&source, &target, true)
    }

    /// ⏱️ Draws a bounded batch of hypotheses; `true` once all are drawn.
    pub fn advance(&mut self) -> bool {
        if self.source.len() < MIN_MERGE_POINTS {
            return true;
        }
        for _ in 0..MERGE_HYPOTHESES_PER_CALL {
            if self.drawn >= MERGE_HYPOTHESES {
                return true;
            }
            let mut rng = Rng::from_seed(self.drawn.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            self.drawn += 1;
            let Some(similarity) = self.fit(&rng.sample_without_replacement(self.source.len(), 3)) else { continue };
            let support = self.inliers(&similarity).len();
            if self.best.is_none_or(|best| support > best.3) {
                self.best = Some((similarity.s, similarity.r, similarity.t, support));
            }
        }
        self.drawn >= MERGE_HYPOTHESES
    }

    /// 🏁️ The best hypothesis refitted over its inliers, with those inliers, when enough points agree.
    pub fn finish(&self) -> Option<(Sim3, Vec<usize>)> {
        let (s, r, t, _) = self.best?;
        let mut similarity = Sim3 { s, r, t };
        let mut inliers = self.inliers(&similarity);
        for _ in 0..2 {
            similarity = self.fit(&inliers)?;
            inliers = self.inliers(&similarity);
        }
        let enough = inliers.len() >= MIN_MERGE_POINTS && inliers.len() as f64 >= MIN_MERGE_SHARE * self.source.len() as f64;
        (enough && similarity.s.is_finite() && similarity.s > 0.0).then_some((similarity, inliers))
    }
}

impl IncrementalSfm {
    /// 🔎️ The search for the similarity that maps this model onto `kept`, over the tracks both hold a point of.
    pub(super) fn similarity_to(&self, kept: &Part) -> SimilaritySearch {
        let shared: Vec<(usize, [f64; 3], [f64; 3])> = self.points.iter().filter_map(|(&track, &own)| kept.points.get(&track).map(|&other| (track, own, other))).collect();
        let (mut source, mut target, mut tolerances) = (Vec::new(), Vec::new(), Vec::new());
        for (track, own, other) in evenly(shared.len(), MERGE_POINTS).map(|index| shared[index]) {
            let seen = self.tracks.tracks[track].iter().filter_map(|&(frame, _)| {
                let (_, pose) = kept.cameras.iter().find(|camera| camera.0 == frame)?;
                Some(norm3(sub3(other, camera_center(pose))) * MERGE_TOLERANCE_FACTOR * self.cfg.ransac_threshold_px / self.intrinsics[frame].fx.max(1.0))
            });
            let Some(tolerance) = seen.min_by(f64::total_cmp) else { continue };
            source.push(own);
            target.push(other);
            tolerances.push(tolerance);
        }
        SimilaritySearch::new(source, target, tolerances)
    }

    /// 🔗️ Brings this model into the frame of `kept` through `similarity` and unites both; a track both hold keeps the
    /// point of `kept`.
    pub(super) fn join(&mut self, kept: Part, similarity: &Sim3) {
        let mut cameras = kept.cameras;
        cameras.extend(self.cameras.iter().map(|&(frame, pose)| {
            let turned = pose.0.r.semio_compose_rs(&similarity.r.inverse());
            (frame, CameraPose(Se3 { r: turned, t: sub3(scale3(pose.0.t, similarity.s), turned.act(similarity.t)) }))
        }));
        let mut points = kept.points;
        for (&track, &point) in &self.points {
            points.entry(track).or_insert_with(|| similarity.act(point));
        }
        self.cameras = cameras;
        self.points = points;
    }

    /// 🔢️ Triangulated observations of every registered camera.
    pub(super) fn camera_support(&self) -> std::collections::BTreeMap<usize, usize> {
        let mut support: std::collections::BTreeMap<usize, usize> = self.cameras.iter().map(|&(frame, _)| (frame, 0)).collect();
        for &track in self.points.keys() {
            for &(frame, _) in &self.tracks.tracks[track] {
                if let Some(count) = support.get_mut(&frame) {
                    *count += 1;
                }
            }
        }
        support
    }

    /// 🗑️ Takes the camera of `frame` out of the model: its observations leave every track, and the points fewer than two
    /// registered cameras still see leave with them.
    pub(super) fn remove_camera(&mut self, frame: usize) {
        self.cameras.retain(|camera| camera.0 != frame);
        for track in &mut self.tracks.tracks {
            track.retain(|entry| entry.0 != frame);
        }
        let registered: std::collections::BTreeSet<usize> = self.cameras.iter().map(|&(frame, _)| frame).collect();
        let lost: Vec<usize> = self.points.keys().copied().filter(|&track| self.tracks.tracks[track].iter().filter(|entry| registered.contains(&entry.0)).count() < 2).collect();
        for track in lost {
            if let Some(point) = self.points.remove(&track) {
                if let Some(events) = self.point_events.as_mut() {
                    events.push((track, point, false));
                }
            }
        }
    }
}
