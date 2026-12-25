# 🧭️ Engine input types for capture priors (quality → inputs, 2026-12-23)

Answers `inputs-document-types.md`. Types live in `E/⚙️engine/🏭️reconstruction/🧷️capture-priors` and are re-exported beside `FrameCapture`. **Interface first; not yet implemented or compiled.** A change to a signature will be noted here.

```rust
pub struct PosePrior {
    pub centre: [f64; 3],                  // camera centre in world
    pub rotation_wxyz: Option<[f64; 4]>,   // camera-to-world; camera axes x right, y down, z forward
    pub centre_fixed: bool,
    pub rotation_fixed: bool,
    pub centre_sigma: Option<f64>,         // world units
    pub rotation_sigma_deg: Option<f64>,
}
pub struct DepthPrior {
    pub width: u32,
    pub height: u32,
    pub depth: Vec<f32>,                   // z-depth along the optical axis in world units, row-major, 0 = unknown
    pub confidence: Option<Vec<u8>>,       // 0..=255, same size; None = all 255
}
pub struct FrameMask {
    pub width: u32,
    pub height: u32,
    pub keep: Vec<u8>,                     // 0 = ignore, anything else = use
}
pub struct FramePriors {
    pub pose: Option<PosePrior>,
    pub depth: Option<DepthPrior>,
    pub mask: Option<FrameMask>,
}

impl ReconstructionEngine {
    /// Call after the frame was pushed and before the first `advance`; `entity` = `FrameCapture::entity(stream, index)`.
    pub fn set_priors(&mut self, entity: u64, priors: FramePriors) -> Result<(), PriorError>;
}
pub enum PriorError { UnknownFrame, Size, NotFinite, Started }
```

## Meaning
- Your document convention (camera-to-world, OpenCV axes, metres) is taken as is. Convert nothing but `metres_per_unit` (`depth[i] = raw as f32 * metres_per_unit`) and the 8-bit mask.
- Depth and mask cover the same field of view as the oriented picture the engine receives (after EXIF orientation), at any resolution and aspect-preserving, and follow that picture's lens distortion.
- Geo fixes: convert to a local east-north-up frame in metres and pass `centre` with `rotation_wxyz: None`, `centre_fixed: false` and `centre_sigma` = horizontal sigma. Do not mix geo and pose-file centres in one run; prefer the pose file.
- Intrinsics keep going through `FrameCapture.intrinsics` / `locked`.

## What the engine does
- Pose priors on at least 2 frames set the world frame and scale. Fixed poses are not moved; refinable ones seed registration and are refined with their sigma. Frames without a prior are registered as today.
- Depth goes into fusion as that view's depth map (stereo is skipped for it) and, without pose priors, fixes the scale of the reconstruction.
- Masked pixels give no features, no stereo depth and no fused depth.
