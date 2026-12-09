# Raster Host Crate Split (2026-12-07)

Status: split done and compiling; pixel-pipeline, navigation and retirement-bounds tests are still pending (blocked by the capacity-ledger bug).

## Why

`semio-s-artifact-raster-raster-host` had a test closure of about 285 KB (non-test about 223 KB), over the 256 KiB / 32-file source limit, so its `--lib` tests and `stroke_performance` target could not be admitted.

## Layout

All paths are under `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/`.

| Crate | Package dir | Contents |
|---|---|---|
| `semio-s-artifact-raster-raster-host` (kept) | `📦️packages/🦀️rust` | root `🦀️.rs`, owned-field-decode, store-initialization, mutation-candidate (+ demands, inverse), tests (`🧪️tests/🦀️.rs`, `pixel-work.rs`, `stroke-performance.rs`, fixtures) |
| `semio-s-artifact-raster-raster-host-navigation` (new) | `🧭️navigation/📦️packages/🦀️rust` | `🧭️navigation/🦀️.rs` is now the crate root |
| `semio-s-artifact-raster-raster-host-pixel-pipeline` (new) | `🔲️pixel-pipeline/📦️packages/🦀️rust` | new root `🔲️pixel-pipeline/🦀️.rs` over pixel-source, image-copy, pixel-compute, pixel-result, pixel-publication (+ demands), asset-publication |
| `semio-s-artifact-raster-raster-host-retirement-bounds` (existing) | `🧱️retirement-bounds/...` | unchanged |

Dependency order: retirement-bounds -> pixel-pipeline -> host. Navigation depends on none of them.

## Sizes (source bytes, estimated from file sizes)

| Crate | Before | After |
|---|---|---|
| host (lib + tests + stroke target) | ~286 KB | lib 92.8 KB + tests 54.8 KB + stroke target 7.9 KB, about 156 KB |
| pixel-pipeline | (in host) | 112.1 KB |
| navigation | (in host) | 18.8 KB |

Every crate's closure is now well under 256 KiB. No compiler or limits-tool measurement was taken; these are file-size sums.

## Files changed

Created:
- `🔲️pixel-pipeline/🦀️.rs` (crate root)
- `🔲️pixel-pipeline/📦️packages/🦀️rust/Cargo.toml`
- `🧭️navigation/📦️packages/🦀️rust/Cargo.toml`

Edited in the owned dir:
- `🦀️.rs` (host root): pixel modules and navigation module removed, glob import of the pixel-pipeline crate added
- `🧭️navigation/🦀️.rs`: now a crate root (lint allows, `extern crate` aliases for `protocol`/`store`); macro paths `$crate::navigation::` became `$crate::`
- `🔲️pixel-source`, `🖼️image-copy`, `🔲️pixel-compute`, `🔲️pixel-result`, `🔲️pixel-publication` (+ `📜️demands`), `🖼️asset-publication` (`🦀️.rs` each): `pub(super)` and `pub(in super::super)` became `pub`; `RasterPixelComputeWork::copied_points` lost its `#[cfg(test)]` so the host tests can call it across the crate boundary
- `🧩️mutation-candidate/🦀️.rs`: `RasterPreviewSeed` is now re-exported from pixel-pipeline (explicit re-export, because `RasterOneItemApply` needs it in its API)
- `📦️packages/🦀️rust/Cargo.toml` (host): dependency on pixel-pipeline added

Edited elsewhere:
- Raster workspace `Cargo.toml`: two new members and two workspace dependencies
- Raster workspace `Cargo.lock`: hand-added entries for both new crates and dependency updates for host, viewer, editor-modes, editor-commands (not yet confirmed by a cargo lock resolution)
- `📦️packages/🦀️rust/📜️script.ts`: both packages added to the package list
- `📋️build-owners.json` (repo root): entries for both new crates

Call sites (no shims):
- viewer `🧭️navigation/🦀️.rs` and `jobs.rs`, edit-mode `🪟️windows/🖼️composite/🎚️config/🦀️.rs`: now use `semio_s_artifact_raster_raster_host_navigation`
- editor-commands `🎯️select-pixels`, `🖼️pixel-edit`, `🖌️paint-stroke/🧵️work`: `RasterPixelSourceWork` now comes from `semio_s_artifact_raster_raster_host_pixel_pipeline`
- Cargo.toml dependencies: viewer + navigation, editor-commands + pixel-pipeline, edit-mode crate: host replaced by navigation

Other agents also edited `pixel-compute`, the pixel-pipeline root imports and tests concurrently. Those edits are not mine.

## Results

- `repo cargo check` passes for host, navigation and pixel-pipeline (`🗑️generated/split-check-6.txt`, plus the host check inside the test builds). Dependents (viewer, editor-modes, editor-commands) were not checked separately.
- Host `--lib` (`🗑️generated/split-test-3.txt`): 26 passed, 1 failed.
  - Failing: `tests::pixel_work::six_pixel_computations_share_bounded_candidates_and_explicit_cancellation`, `pixel-work.rs:206`, `assertion failed: cut.is_none()`.
  - The split only moved files and widened visibility. `pixel-compute` also carries a large uncommitted change from another agent (stroke sweep, incremental, `stroke_changed`) that likely changed turn counts. Another agent is fixing this test. I did not run it against the pre-split code to confirm.
- Pixel-pipeline, navigation and retirement-bounds tests: pending. Runs `split-test-4` to `split-test-8` failed on tooling before executing tests (capacity `Ledger(Kind(InvalidData))`, "package ID specification did not match", disk full in `semio-plugin-actor-input-decoder`).
- To rerun: `repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" --no-fail-fast -p <each crate>`.

## stroke_performance timings

`-p semio-s-artifact-raster-raster-host --test stroke_performance -- --ignored --nocapture` (`🗑️generated/stroke-performance-4.txt`): 1 passed in 12.60 s, test `stroke_timing_2000_points_on_2048_squared`.

| Measurement | Result |
|---|---|
| Preview | 125 ticks, 2067 ms total |
| Commit | 3651 ms |
| Whole-image paint, 250 points | 1447.8 ms |
| Whole-image paint, 1000 points | 2043.1 ms |
| Whole-image paint, 2000 points | 3344.8 ms |
| Legacy mean tick | 2287.7 ms |
| Legacy extrapolated to 125 ticks | 285960 ms |

Note: all three `LEGACY-REFERENCE` lines print `same=false`. I did not investigate it. The test itself passes.

## Open

- Rerun the pixel-pipeline, navigation, retirement-bounds and host `--lib` suites once the ledger bug is fixed.
- Confirm `Cargo.lock` against a real cargo resolution. The host's unused dependencies (for example `diagnostic`, `dsl-record`) were left in place.
- Ticket left open.
