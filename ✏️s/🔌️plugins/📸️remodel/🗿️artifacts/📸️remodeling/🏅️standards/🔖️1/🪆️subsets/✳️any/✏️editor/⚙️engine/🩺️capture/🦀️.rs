//! 🩺️ Why a capture gave no mesh or a weak one, derived from plain counts. Schema of the counts: `🔣️.json` beside this file.

// #region 🔖️Thresholds
/// 📸️ Below this a ring around an object leaves more than 30° between neighbouring photos.
const FEW_PHOTOS: u32 = 12;
/// 🌫️ Share of the offered photos refused as blurred (one in five) that leaves visible gaps.
const BLURRED_ONE_IN: u32 = 5;
const BLURRED_MIN: u32 = 2;
/// 🏝️ Photos outside the largest group that make a second subject rather than strays.
const SEPARATE_MIN: u32 = 3;
/// 🫥️ Keypoints below which a photo has hardly any detail: a fifth of the 500 asked for.
pub const BARE_PHOTO_KEYPOINTS: u32 = 100;
/// 🌘️ Mean luma of 255 below which a photo is too dark.
pub const DARK_PHOTO_LUMA: f32 = 50.0;
/// 🌞️ Mean luma of 255 above which a photo is too bright.
pub const BRIGHT_PHOTO_LUMA: f32 = 205.0;
/// 🔁️ Fewest contradicting pairs, and their share (one in five), that point to look-alike places.
const CONTRADICTING_MIN: u32 = 3;
const CONTRADICTING_ONE_IN: u32 = 5;
/// 🕳️ Share of the surface area filled in without being seen above which a mesh is weak.
pub const WEAK_FILLED_SHARE: f32 = 0.35;
// #endregion 🔖️Thresholds

/// 🧮️ What a run knows about its photos, as plain counts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CaptureFacts {
    pub accepted: u32,
    pub blurred: u32,
    /// 🔘️ Photos whose keypoints were extracted.
    pub featured: u32,
    pub median_keypoints: u32,
    pub bare: u32,
    pub pairs_tried: u32,
    pub verified_pairs: u32,
    pub still_pairs: u32,
    pub contradicting_pairs: u32,
    /// 🔗️ Photos with at least one verified partner.
    pub linked: u32,
    pub groups: u32,
    pub largest_group: u32,
    pub placed: u32,
    pub dark: u32,
    pub bright: u32,
    pub mesh: bool,
    pub filled_share: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureReasonKind {
    FewPhotos,
    Blurred,
    NoTexture,
    NoOverlap,
    TurnedOnly,
    SeparateParts,
    TooDark,
    TooBright,
    RepeatedPattern,
    PhotosNotPlaced,
    PartsUnseen,
}

impl CaptureReasonKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::FewPhotos => "captureFewPhotos",
            Self::Blurred => "captureBlurred",
            Self::NoTexture => "captureNoTexture",
            Self::NoOverlap => "captureNoOverlap",
            Self::TurnedOnly => "captureTurnedOnly",
            Self::SeparateParts => "captureSeparateParts",
            Self::TooDark => "captureTooDark",
            Self::TooBright => "captureTooBright",
            Self::RepeatedPattern => "captureRepeatedPattern",
            Self::PhotosNotPlaced => "capturePhotosNotPlaced",
            Self::PartsUnseen => "capturePartsUnseen",
        }
    }
}

/// 💬️ One reason with the numbers its text names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureReason {
    pub kind: CaptureReasonKind,
    pub args: Vec<u64>,
}

/// 🩺️ The reasons, most useful first; none where the result is good. `weak`: there is a mesh, but not one to trust.
/// `useless`: under a quarter of the photos were placed, so the mesh shows nothing and is not kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CaptureDiagnosis {
    pub weak: bool,
    pub useless: bool,
    pub reasons: Vec<CaptureReason>,
}

impl CaptureDiagnosis {
    pub fn of(facts: &CaptureFacts) -> Self {
        let CaptureFacts { accepted, blurred, featured, median_keypoints, bare, pairs_tried, verified_pairs, still_pairs, contradicting_pairs, linked, groups, largest_group, placed, dark, bright, mesh, filled_share } = *facts;
        let unplaced = placed.saturating_mul(2) < accepted;
        let weak = mesh && (unplaced || filled_share > WEAK_FILLED_SHARE);
        let useless = mesh && placed.saturating_mul(4) < accepted;
        if mesh && !weak {
            return Self::default();
        }
        let mut reasons = Vec::new();
        let mut add = |holds: bool, kind, args: &[u32]| {
            if holds {
                reasons.push(CaptureReason { kind, args: args.iter().map(|&value| u64::from(value)).collect() });
            }
        };
        let matched = pairs_tried > 0 && accepted >= 2;
        add(accepted < FEW_PHOTOS, CaptureReasonKind::FewPhotos, &[accepted]);
        add(blurred >= BLURRED_MIN && blurred.saturating_mul(BLURRED_ONE_IN) >= accepted + blurred, CaptureReasonKind::Blurred, &[blurred, accepted + blurred]);
        add(featured > 0 && (bare.saturating_mul(3) >= featured || median_keypoints < BARE_PHOTO_KEYPOINTS), CaptureReasonKind::NoTexture, &[bare, featured]);
        add(matched && (linked.saturating_mul(3) < accepted.saturating_mul(2) || verified_pairs + 1 < accepted), CaptureReasonKind::NoOverlap, &[linked, accepted]);
        add(verified_pairs > 0 && still_pairs.saturating_mul(2) >= verified_pairs, CaptureReasonKind::TurnedOnly, &[still_pairs, verified_pairs]);
        add(groups >= 2 && linked.saturating_sub(largest_group) >= SEPARATE_MIN && largest_group.saturating_mul(5) < accepted.saturating_mul(4), CaptureReasonKind::SeparateParts, &[groups, largest_group]);
        add(dark > 0 && dark.saturating_mul(3) >= accepted, CaptureReasonKind::TooDark, &[dark, accepted]);
        add(bright > 0 && bright.saturating_mul(3) >= accepted, CaptureReasonKind::TooBright, &[bright, accepted]);
        add(contradicting_pairs >= CONTRADICTING_MIN && contradicting_pairs.saturating_mul(CONTRADICTING_ONE_IN) >= verified_pairs + contradicting_pairs, CaptureReasonKind::RepeatedPattern, &[contradicting_pairs]);
        if reasons.is_empty() && matched && unplaced {
            reasons.push(CaptureReason { kind: CaptureReasonKind::PhotosNotPlaced, args: vec![u64::from(placed), u64::from(accepted)] });
        }
        if mesh && filled_share > WEAK_FILLED_SHARE {
            reasons.push(CaptureReason { kind: CaptureReasonKind::PartsUnseen, args: vec![(filled_share * 100.0).round() as u64] });
        }
        Self { weak, useless, reasons }
    }
}

/// 🕸️ How the verified pairs connect the photos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct PairGraph {
    pub verified: u32,
    pub still: u32,
    pub linked: u32,
    pub groups: u32,
    pub largest: u32,
}

impl PairGraph {
    /// 🔗️ Groups of two or more of `photos` photos joined by `pairs`, each pair flagged when taken from one spot.
    pub fn of(photos: usize, pairs: impl Iterator<Item = (usize, usize, bool)>) -> Self {
        fn root(parent: &mut [usize], mut node: usize) -> usize {
            while parent[node] != node {
                parent[node] = parent[parent[node]];
                node = parent[node];
            }
            node
        }
        let mut graph = Self::default();
        let mut parent: Vec<usize> = (0..photos).collect();
        for (first, second, still) in pairs.filter(|&(first, second, _)| first < photos && second < photos) {
            graph.verified += 1;
            graph.still += u32::from(still);
            let (one, other) = (root(&mut parent, first), root(&mut parent, second));
            parent[one] = other;
        }
        let mut sizes = vec![0u32; photos];
        for photo in 0..photos {
            sizes[root(&mut parent, photo)] += 1;
        }
        for size in sizes.into_iter().filter(|&size| size >= 2) {
            graph.linked += size;
            graph.groups += 1;
            graph.largest = graph.largest.max(size);
        }
        graph
    }
}

#[path = "🧷️priors/🦀️.rs"]
mod priors;
pub use priors::{prior_alignment, DepthPrior, FrameMask, FramePriors, PosePrior, PriorError};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
