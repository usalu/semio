# Incremental Section pick indexing

Review SHA-256 3e8309df1408fd9dac1d3049024b8f25a3189ff42291cdbd73a4a504d230393f, objects in `🗑️generated/section-pick-work-objects`. It applies after `bim-section-combined-review.json` and requires the new `SpatialGridWork` geometry candidate.

`SectionPickWork::prepare` preserves the existing ordered shape construction. Later `advance` turns spend the caller's visit budget on outer vertices, shape finalization and grid measurement/indexing. It exposes progress, retains cancelled work, and publishes one complete pick once only. Existing synchronous `SectionPick::of` drives the same work to completion. The previous pointer-selection fixture is also exercised through one-visit turns.

The neutral fixture specifies a rectangle requiring five vertex visits, one shape finalization and two grid visits. An independent SQLite/AJV oracle passed that case; staged Rust tests also cover zero budget, different turn budgets, cancellation, completion, empty input, identity list and existing selection-order cases. Tree-sitter parsed both postimages. Rust compilation and tests were not run.

This is not a complete bounded cold build. Preparation still synchronously traverses, orders and flattens drawing shapes and consumes precomputed unlined openings and rooms. Per-shape String cloning, vector/map growth, SpatialGrid node allocation and cancelling/retiring partial work do not have exact physical grants. The owner must retain cancelled work until funded retirement and must validate the revision/lease before publishing. No owner or renderer was mounted.
