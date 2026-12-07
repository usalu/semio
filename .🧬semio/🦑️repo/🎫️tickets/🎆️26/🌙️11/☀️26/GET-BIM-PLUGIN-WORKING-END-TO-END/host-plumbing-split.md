# Host-plumbing split: small owner crates for the fast TDD loop

Status: phase 1 implemented and UNVERIFIED (no cargo build or test ran: `repo capacity status` showed -33 to -516 MB spare, below the 2500 MB threshold; one `repo cargo -- update --workspace --offline` was cancelled by the memory warden). Run once, in this order, when capacity allows:
`repo cargo --parallelism=1 -- test -p semio-renderer-wgpu-deadlines`, then `-p semio-renderer-wgpu-surface-lane`, `-p semio-renderer-wgpu-render-snapshot`, `-p semio-renderer-wgpu-browser-output`, then `check -p semio-renderer-wgpu-host-plumbing --lib` (and the wasm32 check of host-plumbing).

## Why the closure is huge

`semio-renderer-wgpu-host-plumbing` mounted six unrelated module files through `#[path]` into one crate, so one `--lib` test build paid for the union of their dependencies. wgpu, wasmtime, cranelift and naga arrive only through `semio-renderer-wgpu-host-base` (worker pool and `RENDERER_IO_WAKE`, used by native_io) and `semio-renderer-wgpu-contracts` (used by input_wire). None of the four moved modules touches either.

## Module dependency analysis

| Module (file stays in place) | Direct framework deps | Needs wgpu/wasmtime | Verdict |
|---|---|---|---|
| deadlines | ui_render | no | extracted |
| surface_lane | plugin-ownership (`RefusedWorkerSource`), job, value, job-worker, job-worker-authority, trace | no | extracted |
| render_snapshot | ui_render, ui-wgpu-hosting (`SemioCursor`), media-slots (`PresentedMediaSlot`), job, value | no (winit only through hosting/media-slots) | extracted |
| browser_original_output | render_snapshot, pack-json, value, job; tests also media-slots, ui_render, hosting, trace, serde_json | no | extracted |
| native_caller + native_launch | actor, plugin-guest-contract, job, value, trace, serde | no (guest-contract is 393 without wasmtime) | phase 2 |
| native_io (original_source, original_invocation) | native_caller, native_launch, host-base worker pool and `RENDERER_IO_WAKE`, native-io service, job-worker, job-payload, async | yes, only via host-base | phase 2 |
| input_wire | contracts, ui_render, ui-wgpu-input | yes, via contracts | stays |

## Design (phase 1, done)

The taxonomy already gives every module its own folder with source, tests and schema. The split therefore moves no source and no test file: each module folder gets a `📦️packages/🦀️rust/Cargo.toml` whose `[lib] path` is the module's own `🦀️.rs`; the `#[path]` test mounts inside those files keep resolving to the same shared test and fixture files, so tests stay with their code and public paths are unchanged.

| New crate | Manifest | Lib root |
|---|---|---|
| `semio-renderer-wgpu-deadlines` | `wgpu/⏰️deadlines/📦️packages/🦀️rust/Cargo.toml` | `⏰️deadlines/🦀️.rs` |
| `semio-renderer-wgpu-surface-lane` | `wgpu/📐️surface-lane/📦️packages/🦀️rust/Cargo.toml` | `📐️surface-lane/🦀️.rs` |
| `semio-renderer-wgpu-render-snapshot` | `wgpu/📸️render-snapshot/📦️packages/🦀️rust/Cargo.toml` | `📸️render-snapshot/🦀️.rs` |
| `semio-renderer-wgpu-browser-output` | `wgpu/🌐️browser-worker/📤️output/📦️packages/🦀️rust/Cargo.toml` | `📤️output/🦀️.rs` |

Changes:
- One added line in render-snapshot (`extern crate semio_renderer_wgpu_media_slots as media_slots;`) and two in browser-output (same plus `extern crate semio_renderer_wgpu_render_snapshot as render_snapshot;`), so the existing `crate::media_slots::` and `crate::render_snapshot::` paths, including the ones in the test files, resolve unchanged. No test file edited.
- host-plumbing `🦀️.rs` replaces the four `#[path]` mounts with `pub use <crate> as deadlines | render_snapshot | browser_original_output | surface_lane;` (explicit re-export, so `semio_renderer_wgpu_host_plumbing::deadlines::X` and every other client path are identical); the unused `extern crate media_slots` is gone.
- host-plumbing `Cargo.toml` depends on the four new crates and drops now-unused `semio-renderer-wgpu-media-slots`, `semio-ui-wgpu-hosting`, `semio-framework-pack-json`, `semio-plugin-ownership`, `semio-framework-job-worker-authority`.
- Root `Cargo.toml` `members`: four entries added next to their siblings (sorted). `Cargo.lock`: four package entries added and the host-plumbing dependency list updated by hand in sorted order, because the supported route `repo cargo -- update --workspace --offline` was cancelled by the memory warden. `repo limits` on the five manifests reports nothing for them; re-run the cargo update route when capacity allows and expect no diff (it would otherwise correct the lock).

## Closure sizes

Measured by walking manifests (normal and build dependencies of path crates, `Cargo.lock` edges for registry crates; own dev-dependencies are inside the set because they are normal-or-own for each tested crate). Numbers are unique packages: total / registry / path.

| Crate | Before | After | wgpu / wasmtime / naga |
|---|---|---|---|
| host-plumbing (all modules) | 930 / 485 / 445 | 934 / 485 / 449 | yes / yes / yes (unchanged: native_io, input_wire remain) |
| deadlines | in 930 | 208 / 72 / 136 | no |
| surface-lane | in 930 | 486 / 159 / 327 | no |
| render-snapshot | in 930 | 486 / 265 / 221 | no (winit only) |
| browser-output | in 930 | 487 / 265 / 222 | no (winit only) |

Raw `Cargo.lock` reachability (it also follows dev-dependencies of every workspace member, so it over-counts what `cargo test -p` builds): host-plumbing 1130 before, 1134 after; deadlines 210; surface-lane 788; render-snapshot and browser-output 1134 (via media-slots' own dev-dependencies, not built for their tests). Use the manifest numbers.

Effect: the 4 modules' tests (deadlines, surface lane, render snapshot, browser output) now build 208 to 487 packages with no wgpu, wasmtime, cranelift or naga, instead of 930. Remaining cost in the new crates: plugin-ownership (surface-lane) and winit via ui-wgpu-hosting (render-snapshot, browser-output).

## Phase 2 (not done; touches files the review just edited and another agent's unverified runs)

1. New crate `semio-renderer-wgpu-native-caller` (native_caller + native_launch together because launch uses the `pub(crate)` `validate` and `from_original_deadline`); its integration test `original_native_frame_caller` mounts the source file itself and moves with it. Closure about 393 (guest-contract, no wasmtime).
2. Move `renderer_worker_pool()` and `RENDERER_IO_WAKE` out of host-base `📥️lifted/🔁️asset-decode-jobs/🦀️.rs` (the pool is two `process_worker_pool` calls; the static is one `AtomicBool` that host-base keeps using through a re-export) into a tiny `semio-renderer-wgpu-worker-pool` crate depending only on `semio-framework-async`.
3. New crate `semio-renderer-wgpu-native-io` (original_source, original_invocation) on 1 and 2 plus native-io service, job-worker, job-payload; replace `crate::native_caller` / `crate::native_launch` / `crate::{renderer_worker_pool,RENDERER_IO_WAKE}` imports with crate paths; the invocation test imports `semio_renderer_wgpu_host_plumbing::native_io` and must import the new crate instead. Dev closure adds `semio-os-infinite-world-scene` (349). Expected total about 420 to 500, no wgpu or wasmtime. host-plumbing re-exports it as `native_io`, `native_caller`, `native_launch`.
4. Result: host-plumbing keeps only input_wire (contracts) and shrinks to a thin facade. Optionally move input_wire into its own crate so the facade has no heavy dependency at all.
5. Wait for the review's pending verification runs (`--lib native_io`, `surface_lane`, `browser_original_output`, which phase 1 already makes cheap) before touching native-io files.

## Files touched
- Created: the four `Cargo.toml` above.
- Edited: `📸️render-snapshot/🦀️.rs`, `🌐️browser-worker/📤️output/🦀️.rs` (extern crate lines), host-plumbing `🦀️.rs` and `📦️packages/🦀️rust/Cargo.toml`, root `Cargo.toml` and `Cargo.lock`.
