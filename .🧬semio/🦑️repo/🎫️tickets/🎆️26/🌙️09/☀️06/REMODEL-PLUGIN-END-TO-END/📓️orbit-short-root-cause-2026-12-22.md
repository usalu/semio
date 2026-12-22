# `orbit-short` trace golden: root cause (2026-12-22)

## Cause

`intensity_centroid_angle` (`⚙️engine/🌟️feature/🔎️detectors/🦀️.rs:190`) returns `m01.atan2(m10)` in `f32`, which binds to the host's `atan2f`. The angle steers the rBRIEF patch (`describe_orb` → `extract_patch`). The synthetic renders have flat regions, so many descriptor bits compare nearly equal samples and a last-bit angle change flips them. Match verdicts, geometric pair verification and triangulation follow.

Apple `atan2f` differs from the correctly rounded value on 143 of the 2,513 keypoint orientations of the short orbit. The engine therefore produces different results on different hosts (macOS, Linux, Windows, wasm). The golden encodes the correctly rounded result; the failing macOS run produced Apple's.

The engine sources did not regress and no intentional change made the golden stale.

## Evidence

Oracle: `🐍️orbit-short-match-oracle.ts`, an independent single-precision TypeScript reimplementation of PNG luma, pyramid, Harris, FAST-9, suppression, spread, orientation, rBRIEF and ratio/cross-check matching over the committed PNGs.

| run | orientation | keypoints | accepted | ratio + cross rejected |
| --- | --- | --- | --- | --- |
| 8 views | correctly rounded | 2513 | **1489** | 6023 |
| 8 views | Apple `atan2f` (`ATAN2=libm`) | 2513 | **1492** | 6020 |
| 36 views | correctly rounded | 11310 | **15057** | |
| 36 views | Apple `atan2f` | 11310 | **15060** | |

- 1492 is what run `20261221T031424108Z-17585-t2x2gz` produced. 1489 and 15057 are the current golden.
- 1492 and 15060 are exactly the golden of commit `0c3e78944af` (2026-10-14). Commit `01324745f80` (2026-11-22) re-recorded 1489 and 15057.
- The trace totals are consistent: queries 7,512 + 8 frames + 8 feature rows + 8 cameras + sparse points + 512 dense + 4 = 8486 (434 points) and 8483 (431 points). The rejected counter adds geometry-dropped matches: 6720 = 6020 + 700, 6718 = 6023 + 695.
- Swapping only `atan2` moves 1489 ↔ 1492. Swapping `expf`, `sinf` or `cosf` for Apple's leaves 1489.
- `git diff 01324745f80..HEAD` shows no change in the feature, images, sfm or triangulation sources. The reconstruction engine only widened two constants' visibility, and the framework geometry edits lie outside feature detection and matching. Toolchain is `nightly-2026-07-20` at both. PNGs are unchanged since `202c4b7b5b1`.
- Why the 2026-11-21 recording got the rounded result is not established. It came from a hand-linked standalone test binary (`📓️camera-calibration-2026-11-21.md`, `📓️verification-2026-11-21.md`), which plausibly resolved `atan2f` to a different implementation.
- The queued bitvec oracle `20261221T035142274Z-27959-bj2w0a` was cancelled during compilation (exit 130) and has no result. It would not have decided this, because it reads the engine's own descriptors.

## Proposed change (not applied: a wasm build is running)

Keep the golden. Make orientation and steering host-independent by evaluating in `f64` and rounding once.

`⚙️engine/🌟️feature/🔎️detectors/🦀️.rs`, end of `intensity_centroid_angle`:

```rust
f64::from(m01).atan2(f64::from(m10)) as f32
```

`⚙️engine/🖼️images/🦀️.rs`, in `extract_patch`:

```rust
let (sin, cos) = f64::from(rotation).sin_cos();
let (sin, cos) = (sin as f32, cos as f32);
```

The oracle's default mode computes exactly these values and reproduces the golden's match counts. The second edit changes no count here and closes the same hazard.

Then run the reconstruction-session tests on macOS. Expected: 8486 / 1489 / 6718 / 434 and, for the full orbit, 119521 / 15057 / 112983 / 1633. Add a language-neutral fixture of `(m01, m10) → angle bits` for inputs where Apple `atan2f` disagrees, checked by the Rust unit test and by the oracle.

## Confidence and limits

- Cause of the match-count difference: high (exact reproduction of both values, 8 and 36 views).
- Sparse points returning to 434 and rejected to 6718: likely, not reproduced. The oracle stops before geometric verification.
- `f64` `atan2`/`sin`/`cos` are not formally correctly rounded across C libraries, but a disagreement surviving the round to `f32` is very rare. Strict bit determinism would need repository-owned implementations. Other `f32` transcendentals (`exp` in blur kernels, `hypot`, `powf`) deserve the same audit.
