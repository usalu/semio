# 📓 28 speed: dense stereo and photo import

## Where the dense time goes
- Source reading: the job runs engine units back to back inside one `step-job` crossing until the 100 ms deadline or the 50 ms preview interval (`🏃️run-job` `step_value`, `step_coarse`). "40 pixels per step" is a work unit, not a turn. So the time is arithmetic (warp, sampling, lens projection), not idle gaps. Preview and publication overhead was not measured in a browser.
- Release components get `opt-level = 3` for the 21 crates in `[workspace.metadata.semio.compute]`, dense included.
- wasm SIMD is off (no `+simd128`). Not enabled: the in-repo interpreter rejects 0xfd ("SIMD is outside the current Semio guest target feature set"), so a SIMD component would not run natively.
- Photos without a calibration get Brown-Conrady lens estimates, so real runs take the slower lens warp.
- Luma conversion and `RefContext` construction were left alone: small by operation count, not timed.

## Changes (identical in R and L; L not compiled)
All under `.../✏️editor/⚙️engine/`.
- `🌫️dense/🧩️patch-match-stereo/🦀️.rs`: one matrix warp for pinhole and lens (lens: distort and project the normalised point, no `motion.apply` per sample); window offsets and ray steps precomputed per matching pass instead of an iterator chain per sample; reference window read by index; a hypothesis is given up as soon as its top-`best_k` mean can no longer beat the current one (before, only when views <= best_k, so never with 4 sources and best 3).
- `🖼️images/🦀️.rs`: `ImageGray::sample` with one slice check, `#[inline]`.
- `📷️camera/🔭️intrinsics/🦀️.rs`: `#[inline]` on `Distortion::distort`.
- Tests: `the_reachable_score_matches_the_ranked_mean_vectors` (+ `🧫️fixtures/🔝️reachable-score.json`, values computed separately in Python), `a_bounded_matching_cost_is_the_projected_cost_or_stays_below_its_floor` (independent oracle through camera projection and `zncc`, pinhole and lens), `bilinear_samples_match_the_pixel_blend_at_and_beyond_every_border` in images.

## Measurements (native arm64, opt-level 3, load average 10 to 22, 7 alternating runs, min / median)
Before the two `#[inline]` attributes.

| case | before | after |
| --- | --- | --- |
| 640x480, 4 sources, pinhole | 1.61 / 2.49 s | 1.35 / 2.09 s |
| 640x480, 4 sources, lens | 2.53 / 4.33 s | 1.99 / 3.18 s |
| 320x240, 3 sources, budget 341 | 0.59 / 0.90 s | 0.53 / 0.78 s |

- Quality: 640x480 depth and confidence bytes identical before and after (pinhole and lens). 320x240 case: within 1 % went 15762 of 30353 to 15773 of 30369.
- Dense tests: 29 passed, 2 ignored, in a direct `rustc` build against the libraries cargo had built (cargo at that moment failed in framework crates being edited in R).
- Unit length is unchanged (40 pixels), so cancellation latency is not worse.

## Expected in the browser
About 15 to 25 % less dense time (355 s to roughly 270 to 300 s). This is an extrapolation from native timings; the wasm effect, including the inline attributes, is not measured.

## Photo import
Measured on the served candidate 8fee71 in headless Chrome by counting worker messages (load 16 to 20): the sample button imports 24 photos in about 6 s, the file picker 8 photos in about 2 s. About 0.25 s per photo, so 2 s per photo did not reproduce and nothing was changed. Guess, not checked: the earlier 75 s waited for quiet, and the held-document poll keeps sending a turn every 3 s. A 36-photo import was not measured.

## Not verified
- The final sources with the two `#[inline]` attributes: not compiled (the cargo run was still waiting for the lock and was stopped).
- `images` tests (new bilinear test), engine-level synthetic-orbit ground truth and coverage tests: not run.
- Wasm build and browser timing.

## Next candidates (not analysed)
Features, matching and bundle before dense; texturing. Coordinator sample run: 24 photos reached texturing at about 4 min 10 s on a loaded machine.

## Shared native test command
`T/🐍️native-test.sh <package> [test args]`.

## Step 1: wasm SIMD (done in source, not yet in a component)
- New `🌫️dense/🧩️patch-match-stereo/🧮️window-warp/🦀️.rs` (no dependencies): warp, lens and bilinear sampling per window; four lanes under `cfg(target_feature = "simd128")`, one at a time elsewhere. Geometry, ray table and lens are now single precision in both paths, so four lanes hold four samples. Fisheye stays scalar.
- Equality: `T/🧪️window-warp-lanes/📜️.sh` compiles the real kernel file both ways to `wasm32-unknown-unknown` and runs 4 x 200000 hypotheses (pinhole, lens, mild and wild): identical bits in all.
- Kernel time in V8 (node, loaded machine): pinhole about 1.1 to 1.5x faster, lens 1.4 to 2x. This is the kernel only, not the dense stage.
- Native (scalar) dense tests with the new kernel: 29 passed, 1 ignored (direct `rustc` build), including the projection oracle. 320x240 case: 15891 of 30427 within 1 % (before all changes 15762 of 30353).
- `T/🐍️native-component.sh` sets `CARGO_TARGET_WASM32_WASIP2_RUSTFLAGS="-C target-feature=+simd128"`; `cargo config get` shows it appended to the four configured flags. The next build recompiles all wasm crates in `~/.rb/t/native`; watch the disk.
- `--enable-simd` added to the `wasm-opt` policy and its fixture in R, L and P (without it the optimizer would reject the module). The policy tests were not run.
- L carries the same source hunks, not compiled in L.

## Step 2: parallel depth maps (approved, built in `~/.rb/rc-par`, not yet in a component)
- Route: three generic `pure` imports `offload-capacity`, `offload-submit(task, input)`, `offload-poll(ticket)`; native hosts answer 0, which keeps the serial path.
- Browser: the generated host shim starts up to four nested workers (cores minus two; fewer under 8 GB) that run a core module `offload.wasm` beside the plugin module; transferred buffers only. A helper nobody polls for 10 s is terminated, which covers cancel and the end of a run. A missing module, a failed helper or an empty answer means the view is computed serially.
- Engine: one view is computed here while further ones are prepared and handed out; depth maps are kept in view order. The run job ends its step while only helpers have work.
- Helper module: the `dense` crate alone, linked as a core module with `--cfg semio_offload_helper`. `cargo rustc -p dense --offline` fails on an undownloaded dependency, so it has to be produced by replaying the component build's `rustc` line for `dense` (`T/🐍️native-offload.sh` does not work yet).
- Packaging: `T/📜️native-module.ts` copies `$SEMIO_OFFLOAD_WASM` into the module folder as `offload.wasm`.
- Changes to merge into R: `T/🗑️generated/28/speed/parallel.patch` (`patch -p1`, dry run clean against R). Not ported to L or P.
- Proven so far: pool tests 3 pass (bun); depth task codec and task-equals-local test pass (direct `rustc`).
