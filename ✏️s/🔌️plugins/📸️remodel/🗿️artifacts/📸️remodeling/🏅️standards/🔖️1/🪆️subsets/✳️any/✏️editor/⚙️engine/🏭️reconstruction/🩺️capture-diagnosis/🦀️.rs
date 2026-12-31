//! 🩺️ The plain counts a run keeps of its photos for the capture diagnosis. See [`super`].

use super::*;

/// ☀️ Most pixels read to judge the exposure of one photo.
const LUMA_SAMPLES: usize = 4096;

/// 📒️ Counts the engine keeps of what it later releases.
#[derive(Default, semio_framework_value::RetireOwned)]
pub(super) struct CaptureTally {
    pub(super) blurred: u32,
    pub(super) dark: u32,
    pub(super) bright: u32,
    pub(super) contradicting_pairs: u32,
    pub(super) keypoints: Vec<u32>,
    pub(super) pairs: Option<PairGraph>,
    pub(super) mesh: bool,
}

/// ☀️ Mean luma of at most [`LUMA_SAMPLES`] evenly spread pixels.
pub(super) fn mean_luma(image: &remodeling_image::ImageRgba8) -> f32 {
    let step = (image.data.len() / 4 / LUMA_SAMPLES).max(1) | 1;
    let (sum, count) = image.data.chunks_exact(4).step_by(step).fold((0.0f32, 0u32), |(sum, count), pixel| (sum + 0.299 * f32::from(pixel[0]) + 0.587 * f32::from(pixel[1]) + 0.114 * f32::from(pixel[2]), count + 1));
    if count == 0 { 0.0 } else { sum / count as f32 }
}

impl ReconstructionEngine {
    /// 🕸️ The connection of the photos by the pairs that survived verification so far.
    pub(super) fn pair_graph(&self) -> PairGraph {
        let verified = self.pairwise_matches.iter().filter(|(_, _, matches)| matches.len() >= PAIR_VERIFICATION_MIN_INLIERS);
        PairGraph::of(self.frames.len(), verified.map(|&(first, second, _)| (first, second, self.still_pairs.contains(&(first, second)))))
    }

    /// 🩺️ The counts [`CaptureDiagnosis::of`] judges, at any point of a run.
    pub fn capture_facts(&self) -> CaptureFacts {
        let count = |value: usize| u32::try_from(value).unwrap_or(u32::MAX);
        let mut keypoints = self.tally.keypoints.clone();
        keypoints.sort_unstable();
        let pairs = self.tally.pairs.unwrap_or_else(|| self.pair_graph());
        CaptureFacts {
            accepted: count(self.accepted_frame_count()),
            blurred: self.tally.blurred,
            featured: count(keypoints.len()),
            median_keypoints: keypoints.get(keypoints.len() / 2).copied().unwrap_or(0),
            bare: count(keypoints.iter().filter(|&&found| found < BARE_PHOTO_KEYPOINTS).count()),
            pairs_tried: count(self.pair_cursor),
            verified_pairs: pairs.verified,
            still_pairs: pairs.still,
            contradicting_pairs: self.tally.contradicting_pairs,
            linked: pairs.linked,
            groups: pairs.groups,
            largest_group: pairs.largest,
            placed: count(self.reconstruction.as_ref().map(|reconstruction| reconstruction.cameras.len()).or_else(|| self.sfm.as_ref().map(|sfm| sfm.registered_count())).unwrap_or(0)),
            dark: self.tally.dark,
            bright: self.tally.bright,
            mesh: self.tally.mesh,
            filled_share: self.watertight_report.as_ref().map_or(0.0, |report| report.filled_area_share),
        }
    }
}
