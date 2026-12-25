# Turn slices of the reconstruction job (2026-12-25)

Staged in `~/.rb/work/turns/origin` (copy of `~/.rb/work/base`) and `~/.rb/work/turns/new` (edited). **Nothing is compiled, formatted or run** (no rustfmt toolchain either); only the stdlib fixture oracle ran and agreed. No turn length was measured. The findings are from reading the code, so the cost ranking is an estimate.

## Split

| Stage | Unit before | Unit now |
| --- | --- | --- |
| all engine stages (session) | every observation of an engine advance in one turn (thousands for a matched pair) | 256 per unit (`OBSERVATIONS_PER_UNIT`); the decision is counted with the last batch |
| dense, fusion, sparse previews | the advance, both view ops (up to 4096 points, 256 cameras) or the dense op (up to 8192 points) encoded in one turn | the ops are queued and one is encoded per unit, then the checkpoint is owed |
| DenseStereo, PatchMatch | bulk phases 4096 pixels per budget unit (about 164k pixels, a whole 320x240 view) | 1024 (about 41k pixels) |
| DenseStereo, view end | whole-map count of measured depths, preview sample, hand-over | new `Tally` phase, 16384 pixels per unit |
| BundleAdjusting | snapshot finish and frame normalization; noise loss, adjustment begin and first accumulation | each its own unit |
| MatchingFeatures | pair rejection, track table and first union; alignment table and first patches | separated |
| EstimatingPoses | SfM construction (tracks and keypoints cloned) and first seed step | separated |
| FusingVolume | meshing region and first 2048 cloud points | separated when there is a cloud |
| Products | 16 content leaves (64 KiB: copy, digest, base64) per unit | 4 |

Results keep their order: observations are read in the engine's order, the engine does not advance while some are unread, the aggregated point steps follow the last batch, queued ops go out before any later op, and dense, track and pose passes only got unit boundaries.

One visible difference: the checkpoint that `decide` owes can now carry a provisional op count that does not yet include the queued view ops. By reading, a resume replays to that decision and appends them once live. The resume law has not been run.

## Unsplit, and likely still over the ceiling

- **One op encode** (`OpBinary::encode_op` and the tick encode, framework and opt-level 0). The dense preview op holds up to 8192 points inline, an `append-content` op 64 KiB of leaves. These are my main suspects for the DenseStereo worst case and the Products slices, and this change does not shorten any single one. Fixes: publish previews and leaves in smaller ops (changes the op list, the pinned `appendContentOps` of 11 and 12, and for previews leaves content entries behind), or give the op and tick codecs a resumable encoder in the framework.
- `MeshPacking::of`, `mesh_is_within_resolution_envelope` and `take_mesh` in the first Products mesh unit (whole mesh; needs a resumable builder in the schema crate).
- `dense_view_indices` with the centres, seen lists and depth median (views x points); `normalize_reconstruction_frame` (whole cloud).
- `reject_inconsistent_pairs` (all pairs); `TrackAlignmentPreparation::new` and `IncrementalSfm::new` (all tracks).
- `meshing_region`, computed twice (sorts the sparse cloud three times); `FusionPreparation::thin` (whole cloud, only when capped).
- One five-point hypothesis with its polish; feature detector construction and `finish`; `still_rotation` on a pair's first unit.
- TSDF 2048 voxels per unit: a masked voxel can read two discs of radius 6.
- Ingest: building the compressed rope of one frame, and one decoder slice.
- Mesh stages: not in the measured list; `new` and `finish` of their cursors and the final `MeshData` clone are whole-mesh.

## Laws

- `one_unit_reads_a_bounded_number_of_engine_observations` (session unit tests; fixture `turnUnits`): 256 per unit, 4 units for 1000 observations, the match counters, and the sliced trace equals the trace of one pass over all observations written directly with a `ToolRunTickWriter`.
- `a_patch_match_advance_covers_a_bounded_number_of_pixels` (dense unit tests; fixture `⏱️turn-units.json`): bounded pixels per advance, and the depth, normal and confidence of the sliced view equal bit for bit those of a run whose budget finishes each phase in one advance.
- Both sit in the existing `mod tests` of their crates, so a normal `cargo test` includes them. Both need no clock and name the stage and the longest unit.
- Third-party oracles (mathjs, `bun:test`): `🧵️reconstruction-session/🧪️tests/🧮️turn-units/🟦️.ts` and `🌫️dense/🧪️tests/⏱️turn-units/🟦️.ts`. They confirm the fixture numbers, not the Rust output. Run once on a scratch copy with the cached bun 1.4.2 and the repo's `node_modules`: 2 pass. Like the sibling `🟦️.ts` oracles, they are not listed in any project target I found; run them with `bun test`.
- The timed law `the_turns_of_a_short_run_keep_the_interactive_ceiling` is unchanged.

## How far bit-identity is checked

| Split | Check |
| --- | --- |
| observation batches | one-pass trace reference and counters, matches only; the point summaries, camera and reframing paths have no one-shot reference |
| PatchMatch bulk phases | sliced against one advance per phase (48x40, one level; not the two-level path) |
| `Tally`, normalization, the pose, track, alignment, bundle and fusion boundaries, queued ops, 4 leaves per unit | no dedicated law; same loops with added returns, covered only by the existing result laws (run ends, content, accuracy bounds, resume) |

None of the Rust laws has run.

## To check when building

`cargo test` for the dense, reconstruction and reconstruction-session crates, then the timed law for the per-stage counts. Laws that depend on turn or checkpoint order (resume at `checkpointIndex` 5, retention, scale) deserve a look first.
