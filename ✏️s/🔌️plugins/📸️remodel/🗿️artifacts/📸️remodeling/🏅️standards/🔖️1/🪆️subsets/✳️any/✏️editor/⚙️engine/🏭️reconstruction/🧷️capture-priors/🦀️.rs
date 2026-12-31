//! 🧷️ What the engine does with the capture priors of its frames. See [`super`].

use super::*;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::{Sim3, So3};

/// ⏱️ Tracks triangulated per unit when the cameras are known.
const KNOWN_TRACKS_PER_STEP: usize = 64;

/// 🚫️ Fixed camera constraints could not be met by a single consistent transform.
pub const FIXED_POSE_CONSTRAINTS_UNSATISFIED: &str = "remodeling.fixed-pose-constraints-unsatisfied";

/// 📏️ Maximum error accepted for a fixed camera centre, in metres.
pub const FIXED_CENTRE_TOLERANCE: f64 = 0.001;

/// 🌐️ Finds one global transform that brings all fixed camera centres into their prior frame.
pub fn fixed_centre_alignment(posed: &[(remodeling_camera::CameraPose, PosePrior)]) -> Option<Sim3> {
    fixed_centre_alignment_with_tolerance(posed, FIXED_CENTRE_TOLERANCE)
}

fn fixed_centre_alignment_with_tolerance(posed: &[(remodeling_camera::CameraPose, PosePrior)], tolerance: f64) -> Option<Sim3> {
    let (first, prior) = posed.first()?;
    let source = first.0.inverse().act([0.0; 3]);
    let translation = Sim3 { s: 1.0, r: So3::identity(), t: std::array::from_fn(|axis| prior.centre[axis] - source[axis]) };
    let fits = |similarity: &Sim3| posed.iter().all(|(camera, prior)| {
        let center = similarity.act(camera.0.inverse().act([0.0; 3]));
        (0..3).map(|axis| (center[axis] - prior.centre[axis]).powi(2)).sum::<f64>().sqrt() <= tolerance
    });
    if fits(&translation) { return Some(translation); }
    let similarity = prior_alignment(posed)?;
    fits(&similarity).then_some(similarity)
}

impl ReconstructionEngine {
    /// 🧷️ Takes what is known about the frame `entity` ([`FrameCapture::entity`]): after the frame was pushed and before the
    /// first [`Self::advance`].
    pub fn set_priors(&mut self, entity: u64, priors: FramePriors) -> Result<(), PriorError> {
        if self.stage != EngineStage::Idle {
            return Err(PriorError::Started);
        }
        if !self.frames.iter().chain(&self.frame_source.frames).any(|frame| FrameCapture::entity(frame.capture.stream, frame.index) == entity) {
            return Err(PriorError::UnknownFrame);
        }
        let FramePriors { pose, depth, mask } = priors;
        let mut kept = FramePriors::default();
        let mut refused = Ok(());
        for part in [FramePriors { pose, ..Default::default() }, FramePriors { depth, ..Default::default() }, FramePriors { mask, ..Default::default() }] {
            match part.validate() {
                Ok(()) => {
                    kept.pose = kept.pose.or(part.pose);
                    kept.depth = kept.depth.or(part.depth);
                    kept.mask = kept.mask.or(part.mask);
                }
                Err(error) => refused = refused.and(Err(error)),
            }
        }
        if kept != FramePriors::default() {
            self.priors.insert(entity, kept);
        }
        refused
    }

    /// 📏️ Converts the one-millimetre world tolerance into reconstruction coordinates.
    pub fn set_fixed_centre_world_scale(&mut self, scale: f64) {
        self.fixed_centre_tolerance = (scale.is_finite() && scale.abs() > 0.0).then(|| FIXED_CENTRE_TOLERANCE / scale.abs()).filter(|value| value.is_finite() && *value > 0.0);
    }

    /// 🔍️ Capture priors attached to an accepted frame entity.
    pub fn prior_for_entity(&self, entity: u64) -> Option<&FramePriors> {
        self.priors.get(&entity)
    }

    /// 📍️ Number of accepted frames that fix their camera centres.
    pub fn fixed_centre_count(&self) -> usize {
        self.frames.iter().chain(&self.frame_source.frames).filter(|frame| self.priors.get(&FrameCapture::entity(frame.capture.stream, frame.index)).and_then(|prior| prior.pose).is_some_and(|pose| pose.centre_fixed)).count()
    }

    /// 📍️ Whether an accepted frame fixes its camera centre.
    pub fn has_fixed_centres(&self) -> bool {
        self.fixed_centre_count() > 0
    }

    /// 🚧️ Partial fixed rotations cannot yet be enforced by the current bundle adjustment.
    pub fn unsupported_fixed_rotations(&self) -> bool {
        let frames = || self.frames.iter().chain(&self.frame_source.frames);
        let pose = |frame: &AcceptedFrame| self.priors.get(&FrameCapture::entity(frame.capture.stream, frame.index)).and_then(|prior| prior.pose);
        let fixed = frames().filter_map(pose).any(|p| p.rotation_fixed);
        fixed && !frames().all(|frame| pose(frame).is_some_and(|p| p.centre_fixed && p.rotation_fixed && p.rotation_wxyz.is_some()))
    }

    fn priors_of(&self, slot: usize) -> Option<&FramePriors> {
        let frame = self.frames.get(slot)?;
        self.priors.get(&FrameCapture::entity(frame.capture.stream, frame.index))
    }

    /// 📏️ Whether the finished model is in the units of the measured depth and the given poses.
    pub fn is_metric(&self) -> bool {
        self.metric
    }

    /// 📏️ The measured depth of the frame in `slot`.
    pub(super) fn depth_prior(&self, slot: usize) -> Option<&DepthPrior> {
        self.priors_of(slot)?.depth.as_ref()
    }

    /// 🎭️ Drops the features of the frame in `slot` that its mask excludes.
    pub(super) fn mask_features(&self, slot: usize, keypoints: &mut Vec<remodeling_feature::Keypoint>, descriptors: &mut Vec<remodeling_feature::Descriptor256>) {
        let Some(mask) = self.priors_of(slot).and_then(|priors| priors.mask.as_ref()) else { return };
        let image = &self.frames[slot].image;
        let kept: Vec<bool> = keypoints.iter().map(|keypoint| mask.keeps([f64::from(keypoint.x), f64::from(keypoint.y)], (image.width, image.height))).collect();
        let mut flags = kept.iter();
        keypoints.retain(|_| flags.next() == Some(&true));
        let mut flags = kept.iter();
        descriptors.retain(|_| flags.next() == Some(&true));
    }

    /// 🎭️ Invalidates the stereo depth the mask of the frame in `slot` excludes.
    pub(super) fn mask_depth_map(&self, map: &mut remodeling_dense::DepthMap, slot: usize) {
        let Some(mask) = self.priors_of(slot).and_then(|priors| priors.mask.as_ref()) else { return };
        let picture = (map.width, map.height);
        for row in 0..map.height {
            for column in 0..map.width {
                if !mask.keeps([f64::from(column), f64::from(row)], picture) {
                    map.depth[(row * map.width + column) as usize] = 0.0;
                }
            }
        }
    }

    /// 🎯️ When every frame has a full fixed pose, places those cameras and triangulates instead of searching for them;
    /// `None` when the search has to run.
    pub(super) fn step_known_cameras(&mut self) -> Option<bool> {
        if self.known_cursor.is_none() {
            let cameras: Vec<(usize, remodeling_camera::CameraPose)> = (0..self.frames.len())
                .filter_map(|slot| {
                    let pose = self.priors_of(slot)?.pose.filter(|pose| pose.centre_fixed && pose.rotation_fixed)?;
                    Some((slot, pose.camera_pose()?))
                })
                .collect();
            if cameras.len() < 2 || cameras.len() < self.frames.len() {
                return None;
            }
            if let Some(recorded) = self.recorded.as_mut() {
                recorded.extend(cameras.iter().map(|&(frame, pose)| EngineObservation::CameraRegistered { frame, pose }));
            }
            self.sfm.as_mut()?.adopt_cameras(cameras);
            self.known_cursor = Some(0);
        }
        let mut cursor = self.known_cursor?;
        let done = self.sfm.as_mut()?.triangulate_known(&mut cursor, KNOWN_TRACKS_PER_STEP);
        self.known_cursor = Some(cursor);
        self.pose_cursor = if done { self.frames.len() } else { 0 };
        Some(!done)
    }

    /// 🌐️ Brings the finished model into the world of the priors: by the pose priors where they determine it, else by the
    /// measured depth, which fixes the scale. Cameras with a fixed pose take it exactly once the model is in their world.
    /// Records whether the model is in the units of the measured depth.
    pub(super) fn apply_priors(&mut self, reconstruction: &mut semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::Reconstruction) -> Result<(), &'static str> {
        let posed: Vec<(usize, PosePrior)> = reconstruction.cameras.iter().enumerate().filter_map(|(index, &(slot, _))| Some((index, self.priors_of(slot)?.pose?))).collect();
        let expected = (0..self.frames.len()).filter(|&slot| self.priors_of(slot).and_then(|prior| prior.pose).is_some_and(|pose| pose.centre_fixed)).count();
        if expected > 0 {
            if posed.iter().filter(|(_, prior)| prior.centre_fixed).count() != expected { return Err(FIXED_POSE_CONSTRAINTS_UNSATISFIED); }
            if expected == 1 {
                if let Some(scale) = self.measured_scale(reconstruction) {
                    reconstruction.transform(&Sim3 { s: scale, r: So3::identity(), t: [0.0; 3] });
                    self.metric = true;
                }
            }
            let fixed: Vec<_> = posed.iter().filter(|(_, prior)| prior.centre_fixed).map(|&(index, prior)| (reconstruction.cameras[index].1, prior)).collect();
            let tolerance = self.fixed_centre_tolerance.ok_or(FIXED_POSE_CONSTRAINTS_UNSATISFIED)?;
            let similarity = fixed_centre_alignment_with_tolerance(&fixed, tolerance).ok_or(FIXED_POSE_CONSTRAINTS_UNSATISFIED)?;
            reconstruction.transform(&similarity);
            self.metric |= fixed.iter().skip(1).any(|(_, prior)| (0..3).map(|axis| (prior.centre[axis] - fixed[0].1.centre[axis]).powi(2)).sum::<f64>() > 1e-12);
        } else {
            let paired: Vec<_> = posed.iter().map(|&(index, prior)| (reconstruction.cameras[index].1, prior)).collect();
            if let Some(similarity) = prior_alignment(&paired) {
                reconstruction.transform(&similarity);
                self.metric = true;
            } else if let Some(scale) = self.measured_scale(reconstruction) {
                reconstruction.transform(&Sim3 { s: scale, r: So3::identity(), t: [0.0; 3] });
                self.metric = true;
            }
        }
        Ok(())
    }

    /// 📏️ Median ratio of measured to reconstructed depth over the model's points, in the cameras that have measured depth.
    fn measured_scale(&self, reconstruction: &semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::Reconstruction) -> Option<f64> {
        let mut ratios = Vec::new();
        for &(slot, pose) in &reconstruction.cameras {
            let (Some(depth), Some(intrinsics)) = (self.depth_prior(slot), reconstruction.intrinsics.get(&slot)) else { continue };
            let picture = (self.frames[slot].image.width, self.frames[slot].image.height);
            for &point in &reconstruction.points {
                let seen = pose.0.act(point);
                if let Some(measured) = intrinsics.project(seen).and_then(|pixel| depth.at(pixel, picture)) {
                    ratios.push(measured / seen[2]);
                }
            }
        }
        ratios.sort_by(f64::total_cmp);
        ratios.get(ratios.len() / 2).copied().filter(|scale| scale.is_finite() && *scale > 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::Se3;

    #[test]
    fn fixed_centres_transform_cameras_and_points_and_refuse_missing() {
        let mut engine = ReconstructionEngine::new(&EngineParams::default());
        let positions = [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
        for (index, position) in positions.iter().enumerate() {
            engine.frames.push(AcceptedFrame { index: index as u32, image: remodeling_image::ImageRgba8 { width: 1, height: 1, data: vec![0;4] }, timestamp_ms: index as f64, capture: FrameCapture::default(), sharpness: 1.0 });
            let centre = [position[0] + 0.125, position[1], position[2]];
            engine.set_priors(index as u64, FramePriors { pose: Some(PosePrior { centre, rotation_wxyz: None, centre_fixed: true, rotation_fixed: false, centre_sigma: None, rotation_sigma_deg: None }), ..Default::default() }).unwrap();
        }
        let cameras = positions.iter().enumerate().map(|(index, centre)| (index, remodeling_camera::CameraPose(Se3 { r: So3::identity(), t: centre.map(|v| -v) }))).collect();
        let mut result = semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::Reconstruction { cameras, points: vec![[2.0,3.0,4.0]], point_track_ids: vec![0], intrinsics: Default::default() };
        let mut missing = result.clone();
        missing.cameras.pop();
        assert_eq!(engine.apply_priors(&mut missing), Err(FIXED_POSE_CONSTRAINTS_UNSATISFIED));
        engine.apply_priors(&mut result).unwrap();
        assert_eq!(result.points, vec![[2.125,3.0,4.0]]);
        for (index, camera) in result.cameras {
            let centre = camera.0.inverse().act([0.0;3]);
            assert_eq!(centre, [positions[index][0] + 0.125, positions[index][1], positions[index][2]]);
            assert_eq!(camera.0.r, So3::identity());
        }
    }

    #[test]
    fn world_scale_sets_the_local_residual_limit() {
        let camera = |x: f64| remodeling_camera::CameraPose(Se3 { r: So3::identity(), t: [-x,0.0,0.0] });
        let prior = |x: f64| PosePrior { centre: [x,0.0,0.0], rotation_wxyz: None, centre_fixed: true, rotation_fixed: false, centre_sigma: None, rotation_sigma_deg: None };
        let posed = [(camera(0.0), prior(0.0)), (camera(1.0), prior(1.00075))];
        assert!(fixed_centre_alignment_with_tolerance(&posed, 0.001).is_some());
        assert!(fixed_centre_alignment_with_tolerance(&posed, 0.0005).is_none());
        let mut engine = ReconstructionEngine::new(&EngineParams::default());
        engine.set_fixed_centre_world_scale(2.0);
        assert_eq!(engine.fixed_centre_tolerance, Some(0.0005));
        engine.set_fixed_centre_world_scale(0.0);
        assert_eq!(engine.fixed_centre_tolerance, None);
    }
}
