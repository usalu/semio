# Cold Section pick traversal

Review SHA-256 6cf66e3423a6a667b1be7dc088ac3c21fb46548cf71fbe8aec0d55199e482611, objects in `🗑️generated/section-pick-work-objects`; it layers on `bim-section-shape-work-review.json`.

`SectionPickWork::cold` starts without walking source data. `advance_cold` borrows the same snapshot and inference each turn, scans drawing region identities incrementally, resumes opening and room BTreeMap iteration by exact key, prepares shapes in source order, and builds the grid. It reports phase and visits, retains cancelled state, refuses to finish a mismatched view, and returns a completed pick once. A missing drawing returns zero and retains pending state. The caller must bind and revalidate the full source revision and publication lease; the worker does not infer a revision from borrowed inputs.

The staged Rust regression compares unlined holes, rooms and pick shapes with the synchronous source for a demo Section at three budgets and an inherited detail view; it also checks view switching and cancellation. An independent SQLite/AJV clip fixture passed, and the opening-order SQLite oracle plus 96 differential cases passed. Tree-sitter parsed both postimages. The Rust compiler and test runner were not run.

One room visit still flattens every ring, sorts all crossings and may emit many rectangles. One shape visit still flattens all its segments. View/category work, ID cloning and map/vector growth have no physical work or allocation grants. Cancelling retains state but no funded retirement worker is mounted. Registered job, retained inference ownership and renderer integration remain separate.
