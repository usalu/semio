//! 🏃️ Motion stage of the reconstruction engine: lends the accepted frames, their keypoints and their
//! registered poses to the bounded motion tracker, one unit per step. See [`super`].

use super::*;

impl ReconstructionEngine {
    /// ⏱️ One bounded motion unit; `true` while units remain.
    pub(super) fn step_tracking_motion(&mut self) -> bool {
        let Some(config) = self.params.motion else { return false };
        let position = self.motion_preparation.as_ref().map_or(0, |preparation| preparation.progress(self.frames.len()).0 as usize);
        let mut order: Vec<usize> = (0..self.frames.len()).collect();
        order.sort_by_key(|&slot| (self.frames[slot].capture.stream, slot));
        if order.get(position).is_some_and(|&slot| self.lacks_frame(slot)) {
            return true;
        }
        let preparation = self.motion_preparation.get_or_insert_with(|| remodeling_motion::MotionPreparation::new(config));
        let reconstruction = self.reconstruction.as_ref();
        let views: Vec<remodeling_motion::MotionView<'_>> = self
            .frames
            .iter()
            .enumerate()
            .map(|(index, frame)| remodeling_motion::MotionView {
                stream: frame.capture.stream,
                frame: frame.index,
                timestamp_ms: frame.timestamp_ms,
                width: frame.image.width,
                height: frame.image.height,
                rgba: &frame.image.data,
                seeds: self.keypoints_per_frame.get(index).map_or(&[][..], Vec::as_slice),
                camera: reconstruction.and_then(|reconstruction| reconstruction.cameras.iter().find(|(view, _)| *view == index).map(|&(_, pose)| (pose, reconstruction.intrinsics[&index]))),
            })
            .collect();
        let progress = preparation.advance(&views);
        drop(views);
        match progress {
            remodeling_motion::MotionProgress::Working => true,
            remodeling_motion::MotionProgress::FrameTracked { frame, tracks } => {
                self.record(EngineObservation::MotionFrameTracked { frame, tracks });
                true
            }
            remodeling_motion::MotionProgress::Complete => {
                self.motion_tracks = preparation.tracks().to_vec();
                self.motion_preparation = None;
                let moving = self.motion_tracks.iter().filter(|track| track.moving).count();
                self.record(EngineObservation::MotionTracksClassified { tracks: self.motion_tracks.len(), moving });
                false
            }
        }
    }

    /// 🛤️ The motion stage's tracks; empty while it has not finished or did not run.
    pub fn motion_tracks(&self) -> &[MotionTrack] {
        &self.motion_tracks
    }
}
