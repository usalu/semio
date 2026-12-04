ready to land: TRc (/Users/ueli/semio-wave-sp/1203/TR/stage, in flight in B193013 since 19:30) and F2b1b (/Users/ueli/semio-wave-sp/1203/F2/stage-b1, after F2d)

# RS20 restage (12/04 19:50)

## TRb -> TRc
- Conflict: live `🪟️overlay/🟦️.ts` gained `containsV1`, `canonicalV1` and `requireDisjointCloneRootsV1` right where the stage adds `landSymlinkV1`. Both kept (the symlink function closed, then live's helpers). Base blob and `bases` updated atomically, id bumped, queue line and FS1b `after` renamed.
- Proof (done before the 19:30 flight): stage-restricted tsc over the 8 stage files, 0 errors. Tests under the pinned python 3.14.4 via `SEMIO_TEST_PYTHON_BINARY`: slots 4 pass, rust-root 4 pass, land overlay-update 5 pass. Nothing was touched after the coordinator's flight notice; the overlay was deleted.

## F2b1 -> F2b1b
- Four hand-resolved files, each rebuilt as live plus the stage's intent (`semio_framework_value` facade replaced by the leaf crates by symbol: `_intrinsic`, `_control_contract`, `_retained_clone`, `_retirement`): `artifact-app-frames`, `router-effect-handler-and-jobs`, `effects/tests/unit`, and the wgpu `browser-worker` output test. Live's new code (try_decode_fault_bytes, `close_original_retained_effect_step`, `OriginalJobFixtureCaller`) is kept. `admit_retained_clone_close` goes through `semio_framework_value_retained_clone::retained_clone::`.
- Chain fix found during proof: 26 Cargo.toml files had the same base as stage-k's tree and both add `derive-root`, so the land would have produced a duplicate-key manifest (reproduced in the overlay). Re-based those 26 to stage-k's tree files (b1's trees already contain k's additions).
- Precheck OK. All four files parse (rustfmt). Full `cargo check` could not be proven: layering the F1/F2 stack gives conflicts and duplicate keys between F1/stage-a3 and F2/stage-k Cargo.toml files (not this lane), and the check stops in `semio-os-history` / `semio-os-infinite-world-model` (E0599/E0433 from other F2b parts) before reaching the three crates. Not-mine issue for the F2 owner: F1/stage-a3 vs F2/stage-k share 15 manifest bases.
