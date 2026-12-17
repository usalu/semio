# s-diff report: R5 2D/5D diff apply without whole-base clone

Status: implemented, NOT yet compiled or test-verified. The scheduler queue (positions 5-7) did not admit my runs within about 90 minutes. The first 2D run reached compilation and failed only in other lanes' in-progress code (`semio-s-artifact-puzzle-2d-tests`: private `board_draw_lod_label` in `✏️editor/🎭️modes/✏️edit/🖼️canvas`, and an E0502 borrow in `⏳️precompute/🪣️fill/⏯️run-job-state-and-search` line 270). Neither is in my files.

## Change
- `◻️2d/…/🧬️schema/🔺️diff/🦀️.rs` and `🖐️5d/…/🧬️schema/🔺️diff/🦀️.rs`: `ColdMutationDiff::apply` no longer does `base.clone()`.
  - Each changed collection and meta is computed from the base (or from the replacement artifact's snapshot) first. All fallible work happens before any install, so a refusal leaves the base untouched.
  - Changed fields are then installed in place through `PreparedField` via a small `install` helper, so untouched fields keep their storage. Cost is O(changed fields).
  - A whole-artifact replacement builds one candidate snapshot from the replacement, moving its unchanged fields, and installs it through `retire_projection` as before.
  - The `*KindCompatibilityKey` derives (`PartialOrd, Ord`) are untouched.
- Tests (new, registered in each subset `🦀️.rs`): `🧪️tests/🔬️apply-sharing/🦀️.rs` under `◻️2d` and `🖐️5d` (`…/🪆️subsets/✳️any/`).
  - A camera-only (2D) or label-only (5D) diff leaves the first-row addresses of nodes/edges (2D) or parts/fasteners (5D) unchanged and equals the whole-clone expectation.
  - An empty diff moves nothing.
  - They pin pointer identity of row storage rather than `Arc::ptr_eq`, because the 2D/5D snapshot fields are plain `PagedList`s, not `Arc`s.

## Residual (needs a schema or framework change)
- `◻️2d/…/✏️editor/📸️snapshot/🦀️.rs:130` applies via `Arc::make_mut(&mut projection.typed)`. That deep-clones the whole snapshot whenever the `Arc` is shared (`PagedList::clone` is O(n)). Structural sharing for the shared case needs per-field `Arc` in the snapshot, which is a snapshot schema change. 3D's `apply_shared` has the same limit, since it clones unchanged fields when shared.

## Re-run
```
LANE=perf bash T/🗑️generated/s-diff/run.sh <log> 4000 --manifest-path <2d|5d>/Cargo.toml -p semio-s-artifact-puzzle-2d --lib apply_sharing
```
`run.sh` is `native-tests.sh` without `--locked`, because `--locked` refuses `◻️2d/Cargo.lock`. Backups of both `Cargo.lock` files are in `T/🗑️generated/s-diff/lock2d.orig` and `lock5d.orig`; compare and restore if a run rewrote them. Background runs (`t2d.log`, `t5d.log`, `c2d.log` there) may still be queued.
