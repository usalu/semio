# Raster stroke latency (2026-12-09), interim: measured, not yet fixed

## Browser measurement (live page, Backdrop selected, Brush, 20 synthetic pointermoves 16 ms apart, then pointerup)

Timeline relative to pointerup (t=0), from a MutationObserver on status nodes:

| t | event |
|---|---|
| during drag | overlay canvas shows the stroke polyline (5632 lit pixels after the moves): a local live preview already exists in `Paint2dHost/✍️editing/🟦️.tsx` (`gesture` state drawn on the overlay). It is a vector polyline, not the rasterized result. |
| +0.01 s | "Editing image; progress and cancellation" (pending) |
| +0.63 s | two operation progress boxes: "Completed units: 8" and "0" (a stream tick operation and the commit operation, both alive) |
| +6.24 s | operation box ends at "Completed units: 112" |
| +6.26 s | "Rendering image" (TS side) starts, ends +6.56 s |
| +7.07 s | "Edit applied" |

So about 6.2 s of the 7.1 s is inside the guest typed-operation publication (112 pump units), 0.3 s is TS composite rendering, 0.5 s is status settle. The guest side is therefore the target; 112 units at about 55 ms each means a few units are very heavy (candidates, per `raster-hot-path-performance-audit-2026-12-06.md` items 1, 2, 6: whole-image rasterize, full compare, full SHA-256, whole-document clone per stream tick; and the stream tick preview operation running ahead of the commit).

Also observed: a window resize triggers a full "Rendering image" pass of several seconds in the TS composite.

## Instrumentation added (temporary, remove after measuring)

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs`: per publication unit trace `[unit] us= stage= items= bytes=` when `SEMIO_STROKE_TRACE` is set.
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🏔️mounted-boot-laws/🦀️.rs`: `mounted::dispatch_measured` and test `mounted_stroke_settles_within_a_frame_budget` (20-point stroke on the demo layer, prints `[stroke-latency] turns work_units copied_bytes wall_ms`; asserts nothing yet).

## Static ranking of the commit path (host `🔨️modules/🏠️host/🧰️owned`)

A commit publishes the stroke as a new whole-image asset: `🔲️pixel-publication` -> `🔲️pixel-result` phases Compute (rasterize), Compare (skipped for strokes via `stroke_changed`), Image (copy of source metadata), Hash (full SHA-256 of the rgba8), Key, Destination (only when the key already exists), then constant-size publication phases and the store seal/publish of the new child.

1. **Hash step size (fixed).** `pixel-result::step` capped every step at `work_budget = fuel_remaining().min(1024)`. Hash advances `demand.copy_bytes.min(work_budget)` = at most 1 KiB per step, so a 512x512 rgba8 (1 MiB) needs about 1024 hash steps; the demands already quote a 32 KiB page, and the same cap throttles Compare (512 B/step), Destination equality (512 B/step) and the rasterizer (`compute` accepts `work_budget.min(65536)` but is given 1024). Each step carries a full receipt, retained-loan, quote and ownership settle in the pump, so per-step overhead (not hashing) dominates in wasm.
2. Store seal of the new image child (1 MiB, base64 now bulk): not yet measured.
3. Stream-tick previews run a whole-document preview apply (`RasterPreviewSeed` makes it incremental); they run as separate operations next to the commit (two progress boxes at +0.63 s).
4. Nothing re-sends pixels across the TS boundary: the mutation carries only points and selection runs.

## Fix applied

`🔲️pixel-result/🦀️.rs`: `RASTER_PIXEL_STEP_WORK_UNITS = 32768` replaces the literal 1024 (fuel still bounds a step; existing pixel-work tests use fuel of 128 or the fixture fuel, so their step counts are unchanged).

## Status

Runs 3 to 5 were cancelled by the host memory warden (swap ceiling) before the test ran. Run 7 (`run7.txt`, `--jobs 2`) has waited 29+ minutes for memory admission: the host reports 0 MB it can provide (memory floor 3276 MB, swap 11.8 of 13.3 GB, load 13), so nothing is admitted. It is still queued; if it gets admitted it prints `[stroke-latency]` and `[unit]` lines.

Earlier: two native measurement runs (`run1.txt`, `run2.txt` in `🗑️generated/stroke/`) both failed before compiling any raster code: the repo CLI crate (`🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli`) does not build, `error[E0433]: cannot find module or crate machine_state` (used in `🧭️repo-cli/🦀️.rs:304`, `📊️execution-status`, `🏃️script-runtime`, `🧰️tools`, `🔖️version`). This is a peer's in-progress refactor of the live tree, not the raster change. No root-cause fix has been applied.

## Next (once the CLI builds again)

0. Rerun: `repo capacity run --memory=3400 -- repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" -p semio-s-artifact-raster-raster-editor-mounted-tests --lib mounted_stroke_settles -- --nocapture`.

1. Read `[unit]` lines: rank units by `us`, check whether stream-tick preview operations precede the commit.
2. Fix the top units (dirty-rect delta instead of whole-image compare/hash; coalesce or skip stream-tick preview work when a commit is pending; avoid whole-document clone per tick).
3. Replace the test's print with bounds on turns, work units and copied bytes; fill the "after" column here.
