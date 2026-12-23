//! 🎯️ Track alignment between track building and pose estimation: every observation of a track is moved to where the patch
//! of the track's middle observation reappears, so one track names one surface point in all its views. See [`super`].

use super::*;

const ALIGNMENT_PIXELS_PER_STEP: usize = 4_096;
const PATCHES_PER_STEP: usize = 8;
const ALIGNMENT_REACH_PX: f32 = 2.5;

#[derive(semio_framework_value::RetireOwned)]
struct ReferencePatch {
    last_frame: usize,
    patch: remodeling_feature::AlignmentPatch,
}

/// 🧵️ The resumable alignment: first the reference patch of every track is sampled frame by frame, then the other
/// observations are aligned frame by frame, so one gray frame and the still needed patches are resident.
#[derive(semio_framework_value::RetireOwned)]
pub struct TrackAlignmentPreparation {
    /// 🎞️ Per frame, the `(track, keypoint)` whose window is the track's reference.
    references: Vec<Vec<(usize, u32)>>,
    /// 🎞️ Per frame, the `(track, keypoint)` to align to their references.
    targets: Vec<Vec<(usize, u32)>>,
    patches: std::collections::BTreeMap<usize, ReferencePatch>,
    aligning: bool,
    frame: usize,
    cursor: usize,
    gray: remodeling_image::ImageGray,
    gray_cursor: usize,
    /// 📏️ Observations moved onto their reference.
    pub aligned: usize,
    /// 📏️ Observations the alignment could not place; they keep their detected position.
    pub unaligned: usize,
}

impl TrackAlignmentPreparation {
    fn new(tracks: &[Vec<(usize, u32)>], frames: usize) -> Self {
        let mut references = vec![Vec::new(); frames];
        let mut targets = vec![Vec::new(); frames];
        let mut ordered = Vec::new();
        for (track, observations) in tracks.iter().enumerate() {
            ordered.clear();
            ordered.extend(observations.iter().copied().filter(|&(frame, _)| frame < frames));
            if ordered.len() < 2 {
                continue;
            }
            ordered.sort_unstable();
            let middle = ordered.len() / 2;
            for (position, &(frame, keypoint)) in ordered.iter().enumerate() {
                if position == middle {
                    references[frame].push((track, keypoint));
                } else {
                    targets[frame].push((track, keypoint));
                }
            }
        }
        Self { references, targets, patches: std::collections::BTreeMap::new(), aligning: false, frame: 0, cursor: 0, gray: remodeling_image::ImageGray { width: 0, height: 0, data: Vec::new() }, gray_cursor: 0, aligned: 0, unaligned: 0 }
    }

    /// 📏️ Completed frame passes of the two per frame.
    pub(super) fn passes(&self) -> usize {
        self.frame + if self.aligning { self.references.len() } else { 0 }
    }

    fn next_frame(&mut self) {
        self.frame += 1;
        self.cursor = 0;
        self.gray.data.clear();
        self.gray_cursor = 0;
    }
}

impl ReconstructionEngine {
    /// 🎯️ One bounded alignment unit: a pixel run of luma, a few reference patches or one aligned observation; `true`
    /// while units remain.
    pub(super) fn step_aligning_tracks(&mut self) -> bool {
        if self.track_alignment.is_none() {
            let tracks = self.tracks.as_ref().map_or(&[][..], |tracks| tracks.tracks.as_slice());
            let frames = self.frames.len().min(self.keypoints_per_frame.len());
            self.track_alignment = Some(TrackAlignmentPreparation::new(tracks, frames));
        }
        let Some(alignment) = self.track_alignment.as_mut() else { return false };
        let frames = alignment.references.len();
        if alignment.frame >= frames {
            if alignment.aligning {
                return false;
            }
            alignment.aligning = true;
            alignment.frame = 0;
            return true;
        }
        let frame = alignment.frame;
        let work = if alignment.aligning { alignment.targets[frame].len() } else { alignment.references[frame].len() };
        if alignment.cursor >= work {
            if alignment.aligning {
                alignment.patches.retain(|_, reference| reference.last_frame > frame);
            }
            alignment.next_frame();
            return true;
        }
        let pixels = self.frames[frame].image.width as usize * self.frames[frame].image.height as usize;
        if alignment.gray_cursor < pixels {
            if self.lacks_frame(frame) {
                return true;
            }
            let (Some(alignment), image) = (self.track_alignment.as_mut(), &self.frames[frame].image) else { return false };
            if alignment.gray_cursor == 0 {
                alignment.gray = remodeling_image::ImageGray { width: image.width, height: image.height, data: Vec::with_capacity(pixels) };
            }
            append_luma_slice(image, &mut alignment.gray, &mut alignment.gray_cursor, ALIGNMENT_PIXELS_PER_STEP, 1);
            return true;
        }
        if alignment.aligning {
            let (track, keypoint) = alignment.targets[frame][alignment.cursor];
            alignment.cursor += 1;
            let Some(reference) = alignment.patches.get(&track) else { return true };
            let observed = &mut self.keypoints_per_frame[frame][keypoint as usize];
            let reach = ALIGNMENT_REACH_PX * f32::from(observed.octave).exp2();
            match reference.patch.align(&alignment.gray, [observed.x, observed.y], reach) {
                Some([x, y]) => {
                    observed.x = x;
                    observed.y = y;
                    alignment.aligned += 1;
                }
                None => alignment.unaligned += 1,
            }
        } else {
            let end = (alignment.cursor + PATCHES_PER_STEP).min(work);
            for &(track, keypoint) in &alignment.references[frame][alignment.cursor..end] {
                let observed = self.keypoints_per_frame[frame][keypoint as usize];
                let last_frame = self.tracks.as_ref().and_then(|tracks| tracks.tracks[track].iter().map(|&(frame, _)| frame).max()).unwrap_or(frame);
                alignment.patches.insert(track, ReferencePatch { last_frame, patch: remodeling_feature::AlignmentPatch::sample(&alignment.gray, [observed.x, observed.y]) });
            }
            alignment.cursor = end;
        }
        true
    }
}
