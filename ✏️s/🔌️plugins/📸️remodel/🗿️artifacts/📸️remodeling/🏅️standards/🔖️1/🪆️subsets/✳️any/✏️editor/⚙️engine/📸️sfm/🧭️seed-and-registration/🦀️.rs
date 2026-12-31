//! 🧭️ Seed and registration steps of the incremental structure from motion: the initial pair, PnP and the two-view fallback, the track triangulation and the bounded seed-pair and registration advances. See [`super`].

use super::*;

// #region 🔖️Incremental
/// 🗺️ Keeps at most `count` correspondences, taking the cells of a grid over the picture in turn, so a dense patch of
/// points does not decide a pose alone.
fn spread_over_picture(points: &mut Vec<[f64; 3]>, pixels: &mut Vec<[f64; 2]>, count: usize) {
    if pixels.len() <= count {
        return;
    }
    let (width, height) = pixels.iter().fold((1.0f64, 1.0f64), |(width, height), pixel| (width.max(pixel[0]), height.max(pixel[1])));
    let mut filled = [0usize; 64];
    let mut order: Vec<(usize, usize)> = pixels
        .iter()
        .enumerate()
        .map(|(index, pixel)| {
            let cell = ((pixel[0].max(0.0) / width * 7.999) as usize) + 8 * ((pixel[1].max(0.0) / height * 7.999) as usize);
            filled[cell] += 1;
            (filled[cell], index)
        })
        .collect();
    order.sort_unstable();
    order.truncate(count);
    *points = order.iter().map(|&(_, index)| points[index]).collect();
    *pixels = order.iter().map(|&(_, index)| pixels[index]).collect();
}

impl IncrementalSfm {
    /// 🌱️ Seeds the reconstruction from an initial pair: estimates the essential matrix + relative pose via
    /// [`estimate_init_pair_essential`] (frame_a at identity, frame_b at the recovered relative pose), then
    /// triangulates every track shared between the two frames.
    #[cfg(test)]
    pub fn init_pair(&mut self, frame_a: usize, frame_b: usize, matches: &[Match]) -> Result<(), SfmError> {
        if matches.len() < 8 {
            return Err(SfmError::InsufficientMatches);
        }
        let corr: Vec<([f64; 2], [f64; 2])> = matches.iter().map(|m| (self.obs_px(frame_a, m.a), self.obs_px(frame_b, m.b))).collect();
        let two_view = estimate_init_pair_essential(&corr, &self.intrinsics[frame_a], &self.intrinsics[frame_b], frame_b as u64).ok_or(SfmError::DegenerateGeometry)?;
        let TwoViewModel::Fundamental(e) = two_view.model else {
            return Err(SfmError::DegenerateGeometry);
        };
        let inlier_rays: Vec<([f64; 2], [f64; 2])> = two_view
            .inliers
            .iter()
            .map(|&idx| {
                let ra = self.intrinsics[frame_a].unproject_ray(corr[idx].0);
                let rb = self.intrinsics[frame_b].unproject_ray(corr[idx].1);
                ([ra[0], ra[1]], [rb[0], rb[1]])
            })
            .collect();
        let relative_pose = decompose_essential(&e, &inlier_rays).ok_or(SfmError::DegenerateGeometry)?;

        self.cameras.clear();
        self.points.clear();
        self.cameras.push((frame_a, CameraPose(Se3::identity())));
        self.cameras.push((frame_b, CameraPose(relative_pose)));

        self.triangulate_new(frame_a);
        self.triangulate_new(frame_b);
        Ok(())
    }

    /// 🎯️ Registers `frame` via PnP against every already-triangulated track observed there.
    #[cfg(test)]
    pub fn register_next(&mut self, frame: usize) -> Result<(), SfmError> {
        if self.is_registered(frame) {
            return Ok(());
        }
        let mut world_pts = Vec::new();
        let mut obs = Vec::new();
        for (track_id, track) in self.tracks.tracks.iter().enumerate() {
            let Some(&point) = self.points.get(&track_id) else { continue };
            let Some(px) = self.track_obs_in(track, frame) else { continue };
            world_pts.push(point);
            obs.push(px);
        }
        let cfg = RansacConfig { threshold: self.cfg.ransac_threshold_px, confidence: 0.999, max_iters: 2000, seed: frame as u64, scoring: RansacScoring::Msac };
        let (pose, _) = pnp_ransac(&self.intrinsics[frame], &world_pts, &obs, &cfg).ok_or(SfmError::PnpFailed)?;
        self.cameras.push((frame, pose));
        Ok(())
    }

    /// 🎯️ Indices of the correspondences `pose` reprojects within the registration tolerance.
    fn registration_inliers(&self, preparation: &RegistrationPreparation, pose: &CameraPose) -> Vec<usize> {
        let limit = self.cfg.ransac_threshold_px * INTERACTIVE_REGISTRATION_THRESHOLD_FACTOR;
        (0..preparation.world_points.len())
            .filter(|&index| reproject(&self.intrinsics[preparation.frame], pose, preparation.world_points[index]).is_some_and(|predicted| (predicted[0] - preparation.observations[index][0]).hypot(predicted[1] - preparation.observations[index][1]) <= limit))
            .collect()
    }

    /// 📍️ Refines the best pose over at most `count` of its inliers and keeps the result when it explains no fewer.
    fn polish_registration(&self, preparation: &mut RegistrationPreparation, count: usize) {
        let Some((pose, support)) = preparation.best else { return };
        let inliers = self.registration_inliers(preparation, &pose);
        if inliers.len() < P3pSolver::SAMPLE_SIZE {
            return;
        }
        let world: Vec<[f64; 3]> = evenly(inliers.len(), count).map(|index| preparation.world_points[inliers[index]]).collect();
        let pixels: Vec<[f64; 2]> = evenly(inliers.len(), count).map(|index| preparation.observations[inliers[index]]).collect();
        let refined = CameraPose(refine_pose_lm_bounded(&self.intrinsics[preparation.frame], &world, &pixels, pose.0, INTERACTIVE_POSE_REFINE_ITERATIONS));
        let refined_support = self.registration_inliers(preparation, &refined).len();
        if refined_support >= support {
            preparation.best = Some((refined, refined_support));
        }
    }

    /// 🎲️ One batch of P3P samples; `true` once enough were drawn for the best share seen.
    fn draw_registration(&self, preparation: &mut RegistrationPreparation) -> bool {
        let intrinsics = &self.intrinsics[preparation.frame];
        let count = preparation.world_points.len();
        let mut improved = false;
        for _ in 0..REGISTRATION_DRAWS_PER_CALL {
            let mut rng = Rng::from_seed(preparation.frame as u64 ^ preparation.attempts.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            preparation.attempts += 1;
            let sample = rng.sample_without_replacement(count, P3pSolver::SAMPLE_SIZE);
            let rays: [[f64; 3]; 3] = std::array::from_fn(|corner| intrinsics.unproject_ray(preparation.observations[sample[corner]]));
            let world: [[f64; 3]; 3] = std::array::from_fn(|corner| preparation.world_points[sample[corner]]);
            for solution in p3p_grunert(&rays, &world) {
                let pose = CameraPose(solution);
                let support = self.registration_inliers(preparation, &pose).len();
                if preparation.best.is_none_or(|(_, best)| support > best) {
                    preparation.best = Some((pose, support));
                    improved = true;
                }
            }
        }
        if improved {
            self.polish_registration(preparation, REGISTRATION_SAMPLE_REFINE);
        }
        let share = preparation.best.map_or(0, |(_, support)| support) as f64 / count as f64;
        let miss = 1.0 - share.powi(P3pSolver::SAMPLE_SIZE as i32);
        let needed = if miss >= 1.0 {
            MAX_INTERACTIVE_REGISTRATION_ATTEMPTS
        } else if miss <= 0.0 {
            MIN_INTERACTIVE_REGISTRATION_ATTEMPTS
        } else {
            (((1.0 - REGISTRATION_CONFIDENCE).ln() / miss.ln()).ceil() as u64).clamp(MIN_INTERACTIVE_REGISTRATION_ATTEMPTS, MAX_INTERACTIVE_REGISTRATION_ATTEMPTS)
        };
        preparation.attempts >= needed
    }

    /// ⚖️ Commits the refined pose when it explains enough correspondences, a large enough share of them and more than
    /// one spot of the picture.
    fn judge_registration(&mut self, preparation: &mut RegistrationPreparation) {
        self.polish_registration(preparation, REGISTRATION_FINAL_REFINE);
        self.polish_registration(preparation, REGISTRATION_FINAL_REFINE);
        let inliers = preparation.best.map_or_else(Vec::new, |(pose, _)| self.registration_inliers(preparation, &pose));
        preparation.inliers = inliers.len();
        let cells = inliers.iter().fold(0u64, |cells, &index| cells | picture_cell(&self.intrinsics[preparation.frame], preparation.observations[index], 8)).count_ones();
        preparation.rejection = if inliers.len() < MIN_REGISTRATION_INLIERS {
            Some(RegistrationRejection::FewInliers)
        } else if (inliers.len() as f64) < MIN_INTERACTIVE_REGISTRATION_INLIER_SHARE * preparation.world_points.len() as f64 {
            Some(RegistrationRejection::LowShare)
        } else if cells < MIN_REGISTRATION_CELLS {
            Some(RegistrationRejection::Clumped)
        } else {
            None
        };
        match preparation.best {
            Some((pose, _)) if preparation.rejection.is_none() => {
                self.cameras.push((preparation.frame, pose));
                preparation.cursor = 0;
                preparation.phase = RegistrationPhase::Triangulate;
            }
            _ => preparation.phase = RegistrationPhase::TwoViewSelect,
        }
    }

    /// 🧵️ Triangulates every not-yet-triangulated track that (a) has an observation in `frame` and (b) is
    /// observed by at least 2 registered cameras overall and meets [`SfmConfig::min_track_length`], via
    /// [`triangulate_and_validate`].
    pub(super) fn triangulate_track(&mut self, track_id: usize, required_frame: Option<usize>) {
        if self.points.contains_key(&track_id) {
            return;
        }
        let Some(track) = self.tracks.tracks.get(track_id) else { return };
        if track.len() < self.cfg.min_track_length || required_frame.is_some_and(|frame| !track.iter().any(|&(observed, _)| observed == frame)) {
            return;
        }
        let mut poses = Vec::with_capacity(track.len().min(MAX_INTERACTIVE_TRACK_OBSERVATIONS));
        let mut observations = Vec::with_capacity(track.len().min(MAX_INTERACTIVE_TRACK_OBSERVATIONS));
        for (frame, keypoint) in evenly(track.len(), MAX_INTERACTIVE_TRACK_OBSERVATIONS).map(|index| track[index]) {
            let Some(pose) = self.pose_of(frame) else { continue };
            poses.push((pose, self.intrinsics[frame]));
            observations.push(self.obs_px(frame, keypoint));
        }
        if poses.len() < 2 {
            return;
        }
        if let Some(point) = triangulate_and_validate(&poses, &observations, self.cfg.min_triangulation_angle_rad, self.cfg.ransac_threshold_px * 3.0) {
            self.points.insert(track_id, point);
            if let Some(events) = self.point_events.as_mut() {
                events.push((track_id, point, true));
            }
        }
    }

    /// 🌱️ Advances seed correspondence collection, fixed-size essential solve, or one triangulation.
    pub fn advance_seed_pair(&mut self, preparation: &mut SeedPairPreparation, work_budget: usize) -> Result<bool, SfmError> {
        match preparation.phase {
            SeedPairPhase::Collect => {
                let end = preparation.cursor.saturating_add(work_budget.max(1)).min(preparation.matches.len());
                for matched in &preparation.matches[preparation.cursor..end] {
                    preparation.correspondences.push((self.obs_px(preparation.frame_a, matched.a), self.obs_px(preparation.frame_b, matched.b)));
                }
                preparation.cursor = end;
                if end == preparation.matches.len() {
                    preparation.phase = SeedPairPhase::Solve;
                }
            }
            SeedPairPhase::Solve => {
                if preparation.correspondences.len() < 8 {
                    return Err(SfmError::InsufficientMatches);
                }
                let a = &self.intrinsics[preparation.frame_a];
                let b = &self.intrinsics[preparation.frame_b];
                let threshold = self.cfg.ransac_threshold_px / a.fx.max(a.fy).max(b.fx).max(b.fy).max(1.0);
                let seed = (preparation.frame_a as u64) << 32 ^ preparation.frame_b as u64 ^ (preparation.attempts as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                let candidate = estimate_essential_five_point_bounded(&preparation.correspondences, a, b, threshold, seed, SEED_HYPOTHESES_PER_CALL, 0);
                let linear = || {
                    let linear = estimate_essential_with_threshold(&preparation.correspondences, a, b, threshold, MAX_INTERACTIVE_SEED_HYPOTHESES).ok_or(SfmError::DegenerateGeometry)?;
                    let TwoViewModel::Fundamental(essential) = linear.model else { return Err(SfmError::DegenerateGeometry) };
                    let rays: Vec<([f64; 2], [f64; 2])> = linear
                        .inliers
                        .iter()
                        .take(MAX_INTERACTIVE_SEED_CORRESPONDENCES)
                        .map(|&index| {
                            let left = self.intrinsics[preparation.frame_a].unproject_ray(preparation.correspondences[index].0);
                            let right = self.intrinsics[preparation.frame_b].unproject_ray(preparation.correspondences[index].1);
                            ([left[0], left[1]], [right[0], right[1]])
                        })
                        .collect();
                    decompose_essential(&essential, &rays).ok_or(SfmError::DegenerateGeometry)?;
                    Ok::<TwoViewResult, SfmError>(linear)
                };
                if preparation.attempts == 0 {
                    let spread = |side: usize| {
                        let coordinate = |pair: &([f64; 2], [f64; 2])| if side == 0 { pair.0 } else { pair.1 };
                        let first = coordinate(&preparation.correspondences[0]);
                        preparation.correspondences.iter().map(|pair| { let p = coordinate(pair); (p[0] - first[0]).abs().max((p[1] - first[1]).abs()) }).fold(0.0f64, f64::max)
                    };
                    if spread(0) < 1e-9 || spread(1) < 1e-9 {
                        return Err(SfmError::DegenerateGeometry);
                    }
                }
                if let Some(candidate) = candidate {
                    if candidate.score < preparation.best_raw_score {
                        preparation.best_raw_score = candidate.score;
                        let polished = polish_essential(candidate, &preparation.correspondences, a, b, threshold);
                        if preparation.best.as_ref().is_none_or(|best| polished.inliers.len() >= best.inliers.len()) {
                            preparation.best = Some(polished);
                        }
                    }
                }
                preparation.attempts += 1;
                if preparation.attempts < SEED_SOLVE_CALLS {
                    return Ok(false);
                }
                let estimate = match preparation.best.take().filter(|estimate| estimate.inliers.len() >= 8) {
                    Some(estimate) => polish_essential(estimate, &preparation.correspondences, a, b, threshold),
                    None => linear()?,
                };
                let TwoViewModel::Fundamental(essential) = estimate.model else { return Err(SfmError::DegenerateGeometry) };
                let rays: Vec<([f64; 2], [f64; 2])> = estimate
                    .inliers
                    .iter()
                    .take(MAX_INTERACTIVE_SEED_CORRESPONDENCES)
                    .map(|&index| {
                        let left = self.intrinsics[preparation.frame_a].unproject_ray(preparation.correspondences[index].0);
                        let right = self.intrinsics[preparation.frame_b].unproject_ray(preparation.correspondences[index].1);
                        ([left[0], left[1]], [right[0], right[1]])
                    })
                    .collect();
                let relative = decompose_essential(&essential, &rays).ok_or(SfmError::DegenerateGeometry)?;
                self.cameras.clear();
                self.points.clear();
                self.cameras.push((preparation.frame_a, CameraPose(Se3::identity())));
                self.cameras.push((preparation.frame_b, CameraPose(relative)));
                preparation.cursor = 0;
                preparation.phase = SeedPairPhase::Triangulate;
            }
            SeedPairPhase::Triangulate => {
                for _ in 0..work_budget.max(1) {
                    if preparation.cursor >= self.tracks.tracks.len() {
                        preparation.phase = SeedPairPhase::Done;
                        break;
                    }
                    self.triangulate_track(preparation.cursor, None);
                    preparation.cursor += 1;
                }
            }
            SeedPairPhase::Done => {}
        }
        Ok(preparation.phase == SeedPairPhase::Done)
    }

    /// 🎯️ Advances one frame through correspondence collection, batches of P3P samples, the refinement over the inliers
    /// and per-track triangulation; a two-view pose against the best-matched camera is the fallback.
    pub fn advance_registration(&mut self, preparation: &mut RegistrationPreparation, work_budget: usize) -> Result<bool, SfmError> {
        match preparation.phase {
            RegistrationPhase::Collect => {
                for _ in 0..work_budget.max(1) {
                    if preparation.cursor >= self.tracks.tracks.len() {
                        spread_over_picture(&mut preparation.world_points, &mut preparation.observations, MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES);
                        preparation.phase = RegistrationPhase::Solve;
                        break;
                    }
                    let track_id = preparation.cursor;
                    preparation.cursor += 1;
                    let Some(&point) = self.points.get(&track_id) else { continue };
                    let Some(pixel) = self.track_obs_in(&self.tracks.tracks[track_id], preparation.frame) else { continue };
                    preparation.world_points.push(point);
                    preparation.observations.push(pixel);
                }
            }
            RegistrationPhase::Solve => {
                if preparation.world_points.len() < P3pSolver::SAMPLE_SIZE {
                    preparation.rejection = Some(RegistrationRejection::FewPoints);
                    preparation.phase = RegistrationPhase::Failed;
                } else if self.draw_registration(preparation) {
                    preparation.phase = RegistrationPhase::Refine;
                }
            }
            RegistrationPhase::Refine => self.judge_registration(preparation),
            RegistrationPhase::TwoViewSelect => {
                if preparation.world_points.len() < MIN_FALLBACK_POINTS {
                    preparation.phase = RegistrationPhase::Failed;
                    return Ok(false);
                }
                let registered: std::collections::BTreeSet<usize> = self.cameras.iter().map(|&(frame, _)| frame).collect();
                let mut best: Option<(usize, usize)> = None;
                for &(a, b, ref matches) in &self.pairwise_matches {
                    if matches.len() < 8 {
                        continue;
                    }
                    let reference = if a == preparation.frame && registered.contains(&b) {
                        b
                    } else if b == preparation.frame && registered.contains(&a) {
                        a
                    } else {
                        continue;
                    };
                    if best.is_none_or(|(_, count)| matches.len() > count) {
                        best = Some((reference, matches.len()));
                    }
                }
                match best {
                    Some((reference, _)) => {
                        preparation.two_view = Some(Box::new(TwoViewFallback {
                            reference,
                            correspondences: Vec::with_capacity(MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES),
                            attempts: 0,
                            best: None,
                            relative: None,
                            cursor: 0,
                            scales: Vec::new(),
                            shared: Vec::new(),
                        }));
                        preparation.phase = RegistrationPhase::TwoViewCollect;
                    }
                    None => preparation.phase = RegistrationPhase::Failed,
                }
            }
            RegistrationPhase::TwoViewCollect => {
                let fallback = preparation.two_view.as_mut().expect("two-view fallback");
                let mut collected: Vec<([f64; 2], [f64; 2])> = Vec::new();
                for &(a, b, ref matches) in &self.pairwise_matches {
                    let flip = if a == fallback.reference && b == preparation.frame {
                        false
                    } else if a == preparation.frame && b == fallback.reference {
                        true
                    } else {
                        continue;
                    };
                    let stride = matches.len().div_ceil(MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES).max(1);
                    for matched in matches.iter().step_by(stride) {
                        let pair = if flip { (self.obs_px(fallback.reference, matched.b), self.obs_px(preparation.frame, matched.a)) } else { (self.obs_px(fallback.reference, matched.a), self.obs_px(preparation.frame, matched.b)) };
                        if collected.len() < MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES {
                            collected.push(pair);
                        }
                    }
                }
                fallback.correspondences = collected;
                preparation.phase = if fallback.correspondences.len() >= 8 { RegistrationPhase::TwoViewSolve } else { RegistrationPhase::Failed };
            }
            RegistrationPhase::TwoViewSolve => {
                const FIVE_POINT_THRESHOLD: f64 = 0.005;
                let frame = preparation.frame;
                let fallback = preparation.two_view.as_mut().expect("two-view fallback");
                let a = &self.intrinsics[fallback.reference];
                let b = &self.intrinsics[frame];
                let seed = (frame as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ fallback.attempts as u64;
                let candidates = [
                    estimate_essential_five_point_bounded(&fallback.correspondences, a, b, FIVE_POINT_THRESHOLD, seed, INTERACTIVE_TWO_VIEW_HYPOTHESES_PER_CALL, 0),
                    estimate_essential_with_limit(&fallback.correspondences, a, b, INTERACTIVE_TWO_VIEW_HYPOTHESES_PER_CALL),
                ];
                for candidate in candidates.into_iter().flatten() {
                    if fallback.best.as_ref().is_none_or(|best| candidate.score < best.score) {
                        fallback.best = Some(candidate);
                    }
                }
                fallback.attempts += 1;
                if fallback.attempts < MAX_INTERACTIVE_TWO_VIEW_ATTEMPTS {
                    return Ok(false);
                }
                if let Some(best) = fallback.best.take() {
                    fallback.best = Some(polish_essential(best, &fallback.correspondences, a, b, FIVE_POINT_THRESHOLD));
                }
                let relative = fallback.best.as_ref().and_then(|estimate| {
                    let TwoViewModel::Fundamental(essential) = estimate.model else { return None };
                    let rays: Vec<([f64; 2], [f64; 2])> = estimate
                        .inliers
                        .iter()
                        .take(MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES)
                        .map(|&index| {
                            let left = a.unproject_ray(fallback.correspondences[index].0);
                            let right = b.unproject_ray(fallback.correspondences[index].1);
                            ([left[0], left[1]], [right[0], right[1]])
                        })
                        .collect();
                    decompose_essential(&essential, &rays)
                });
                match relative {
                    Some(relative) => {
                        fallback.relative = Some(relative);
                        fallback.cursor = 0;
                        preparation.phase = RegistrationPhase::TwoViewScale;
                    }
                    None => preparation.phase = RegistrationPhase::Failed,
                }
            }
            RegistrationPhase::TwoViewScale => {
                let frame = preparation.frame;
                let limit = self.tracks.tracks.len();
                for _ in 0..work_budget.max(1) {
                    let fallback = preparation.two_view.as_mut().expect("two-view fallback");
                    if fallback.cursor >= limit {
                        preparation.phase = RegistrationPhase::TwoViewCommit;
                        break;
                    }
                    let track_id = fallback.cursor;
                    fallback.cursor += 1;
                    let reference = fallback.reference;
                    let relative = fallback.relative.expect("solved relative pose");
                    let Some(&point) = self.points.get(&track_id) else { continue };
                    let track = &self.tracks.tracks[track_id];
                    let (Some(pixel_reference), Some(pixel_frame)) = (self.track_obs_in(track, reference), self.track_obs_in(track, frame)) else { continue };
                    let ray_reference = self.intrinsics[reference].unproject_ray(pixel_reference);
                    let ray_frame = self.intrinsics[frame].unproject_ray(pixel_frame);
                    let rotation = mat3d_to_array(&relative.r.0);
                    let Some(unit_point) = triangulate_normalized_pair(&rotation, relative.t, [ray_reference[0], ray_reference[1]], [ray_frame[0], ray_frame[1]]) else { continue };
                    let Some(reference_pose) = self.pose_of(reference) else { continue };
                    let metric_distance = norm3(sub3(point, camera_center(&reference_pose)));
                    let unit_distance = norm3(unit_point);
                    if unit_distance < 1e-9 || metric_distance < 1e-9 {
                        continue;
                    }
                    let fallback = preparation.two_view.as_mut().expect("two-view fallback");
                    if fallback.scales.len() < MAX_INTERACTIVE_REGISTRATION_CORRESPONDENCES {
                        fallback.scales.push(metric_distance / unit_distance);
                        fallback.shared.push((point, pixel_frame));
                    }
                }
            }
            RegistrationPhase::TwoViewCommit => {
                let frame = preparation.frame;
                let fallback = preparation.two_view.as_mut().expect("two-view fallback");
                let relative = fallback.relative.expect("solved relative pose");
                let Some(reference_pose) = self.pose_of(fallback.reference) else {
                    preparation.phase = RegistrationPhase::Failed;
                    return Ok(false);
                };
                if fallback.scales.len() < MIN_FALLBACK_POINTS {
                    preparation.phase = RegistrationPhase::Failed;
                    return Ok(false);
                }
                fallback.scales.sort_by(f64::total_cmp);
                let scale = fallback.scales[fallback.scales.len() / 2];
                if !scale.is_finite() || scale <= 1e-9 {
                    preparation.phase = RegistrationPhase::Failed;
                    return Ok(false);
                }
                let pose = CameraPose(Se3 { r: relative.r, t: scale3(relative.t, scale) }.semio_compose_rs(&reference_pose.0));
                let maximum_reprojection = self.cfg.ransac_threshold_px * 3.0;
                let consistent = fallback.shared.iter().filter(|&&(point, pixel)| reproject(&self.intrinsics[frame], &pose, point).is_some_and(|predicted| (predicted[0] - pixel[0]).hypot(predicted[1] - pixel[1]) <= maximum_reprojection)).count();
                if consistent < MIN_FALLBACK_POINTS || 2 * consistent < fallback.shared.len() {
                    preparation.phase = RegistrationPhase::Failed;
                    return Ok(false);
                }
                self.cameras.push((frame, pose));
                preparation.rejection = None;
                preparation.inliers = consistent;
                preparation.two_view = None;
                preparation.cursor = 0;
                preparation.phase = RegistrationPhase::Triangulate;
            }
            RegistrationPhase::Triangulate => {
                for _ in 0..work_budget.max(1) {
                    if preparation.cursor >= self.tracks.tracks.len() {
                        preparation.phase = RegistrationPhase::Done;
                        break;
                    }
                    self.triangulate_track(preparation.cursor, Some(preparation.frame));
                    preparation.cursor += 1;
                }
            }
            RegistrationPhase::Done => return Ok(true),
            RegistrationPhase::Failed => return Err(SfmError::PnpFailed),
        }
        Ok(preparation.phase == RegistrationPhase::Done)
    }
}
// #endregion 🔖️Incremental
