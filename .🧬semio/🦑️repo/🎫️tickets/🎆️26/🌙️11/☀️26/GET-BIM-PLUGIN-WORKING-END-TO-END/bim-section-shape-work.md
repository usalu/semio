# Incremental Section shape preparation

Review SHA-256 ae446818470d7b2b030771e341d83a07a0f2fdfd12708ddc036fa55b9a28c0e2; objects under `🗑️generated/section-pick-work-objects`. It applies after `bim-section-pick-work-review.json`.

`SectionPickWork::begin(lease)` does not traverse drawing or unlined input. Each `prepare_step` visits at most the supplied number of precomputed holes, regions, pending host insertions, reversal elements, rooms, polylines or phase transitions. It retains and checks the generation lease, reports stale and cancelled work, preserves the existing last-host/reverse-insertion order, and leaves incomplete shapes unpublished. The caller supplies the same immutable revision-qualified inputs on each turn and must revalidate the lease before publication. After preparation, existing `advance` builds bounds and grid in visits.

The neutral opening-order fixture was checked by an independent SQLite query and the staged ordering was differentially compared with the former insertion algorithm for 96 cases. The staged Rust test covers one-visit turns, zero budget, stale leases both before and after preparation, cancellation and exact shape order. Both source files parsed with tree-sitter. Rust compilation and tests were not run.

This is not the requested fully cold snapshot-to-pick pipeline. It consumes an already-built `Unlined`, whose opening and room discovery currently walks inference synchronously; individual shape/arc flattening, per-room ring intersection and crossing sort can still be large. Vec and BTreeMap growth, unused host removal and cancellation retirement are not covered by exact physical grants. No registered job, owner, or renderer was mounted.
