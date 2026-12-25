//! 🧩️ Sorts what a mixed selection brought onto the frames of the document: poses, depth, confidence and masks are matched to
//! frames by file name, and everything that found no frame is named. Pure: no document access.

use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera::captures::ImportedPose;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::{classify_companion, match_companion_stem, CompanionKind};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{CameraPose, DepthReference, FramePrior, MaskReference};

/// 📎️ One stored depth, confidence or mask raster and the file it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredCompanion {
    pub file_name: String,
    pub asset_id: String,
    pub width: u32,
    pub height: u32,
    pub metres_per_unit: f64,
}

/// 🧾️ What one import matched; `unmatched` names the files and pose entries no frame answers to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MatchSummary {
    pub posed: usize,
    pub depth: usize,
    pub confidence: usize,
    pub masks: usize,
    pub unmatched: Vec<String>,
}

/// 🗺️ The frame records that changed, the pose entry each posed one got (for its camera) and the summary.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CapturePlan {
    pub changed: Vec<FramePrior>,
    pub posed: Vec<(String, usize)>,
    pub summary: MatchSummary,
}

/// 🏷️ The last segment of a path written with either separator.
pub fn file_name_of(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// 🔎️ The frame a companion or pose entry names: its classified stem, else its own file name.
fn frame_of(path: &str, names: &[&str]) -> Option<usize> {
    let stem = classify_companion(path).map_or_else(|| file_name_of(path).to_string(), |companion| companion.stem);
    match_companion_stem(&stem, names)
}

/// 🧩️ Matches `companions` and `poses` to `frames`. A pose file's own depth or mask path wins over a name pattern.
pub fn plan_captures(frames: &[FramePrior], companions: &[StoredCompanion], poses: &[ImportedPose]) -> CapturePlan {
    let names: Vec<&str> = frames.iter().map(|frame| frame.file_name.as_str()).collect();
    let mut next = frames.to_vec();
    let mut plan = CapturePlan::default();
    let mut claimed: Vec<Option<usize>> = vec![None; companions.len()];
    for (index, pose) in poses.iter().enumerate() {
        let Some(at) = frame_of(&pose.name, &names) else {
            plan.summary.unmatched.push(pose.name.clone());
            continue;
        };
        next[at].pose = Some(CameraPose { position: pose.position, rotation_wxyz: Some(pose.rotation_wxyz), position_fixed: pose.position_sigma_m.is_none(), rotation_fixed: pose.rotation_sigma_deg.is_none(), position_sigma_m: pose.position_sigma_m, rotation_sigma_deg: pose.rotation_sigma_deg });
        plan.posed.push((next[at].asset_id.clone(), index));
        plan.summary.posed += 1;
        for path in [&pose.depth_path, &pose.mask_path].into_iter().flatten() {
            if let Some(companion) = companions.iter().position(|companion| file_name_of(&companion.file_name) == file_name_of(path)) {
                claimed[companion] = Some(at);
            }
        }
    }
    let mut confidences = Vec::new();
    for (companion, claim) in companions.iter().zip(claimed) {
        let kind = classify_companion(&companion.file_name).map(|found| found.kind);
        let Some((at, kind)) = claim.or_else(|| frame_of(&companion.file_name, &names)).zip(kind) else {
            plan.summary.unmatched.push(companion.file_name.clone());
            continue;
        };
        match kind {
            CompanionKind::Depth => {
                next[at].depth = Some(DepthReference { asset_id: companion.asset_id.clone(), width: companion.width, height: companion.height, metres_per_unit: companion.metres_per_unit, confidence_asset_id: next[at].depth.as_ref().and_then(|depth| depth.confidence_asset_id.clone()) });
                plan.summary.depth += 1;
            }
            CompanionKind::Mask => {
                next[at].mask = Some(MaskReference { asset_id: companion.asset_id.clone(), width: companion.width, height: companion.height });
                plan.summary.masks += 1;
            }
            CompanionKind::Confidence => confidences.push((at, companion)),
        }
    }
    for (at, companion) in confidences {
        match next[at].depth.as_mut().filter(|depth| (depth.width, depth.height) == (companion.width, companion.height)) {
            Some(depth) => {
                depth.confidence_asset_id = Some(companion.asset_id.clone());
                plan.summary.confidence += 1;
            }
            None => plan.summary.unmatched.push(companion.file_name.clone()),
        }
    }
    plan.changed = next.into_iter().zip(frames).filter(|(after, before)| after != *before).map(|(after, _)| after).collect();
    plan
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️sorting/🦀️.rs"]
mod tests;
