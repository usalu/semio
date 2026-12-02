# Direct WFC 3D Engine Solve

On 2026-12-02, the ticket-owned `wfc-engine-direct.rs` was compiled directly with the pinned Rust compiler and already-built foundation, job, framework-job and serde_json rlibs and metadata in `J:/t/codex-wfc-harness-build`. No Cargo rebuild or shared lockfile modification was performed. The first run overflowed the default main-thread stack; the harness was then run on a 64 MiB thread, matching the repository test-stack setting. A first headless attempt using the smaller generic grant returned worker admission pending; the final run used the same explicit retained stock as the production 3D headless adapter.

The final executable exited 0 and printed:

- Two-room corridor: 3 assignments match the committed fixture and graph rules.
- Wall-roof facade strip: 4 assignments match the committed fixture and graph rules.
- Tower stack: 5 assignments match the committed fixture and graph rules.

For each authored DSL asset, the harness extracts the seed, slot IDs and pins, edges, tile IDs and weights, and rule rows. It checks their counts, seed and tile list against the committed outcome JSON, reconstructs the production inference adapter's model, bidirectional topology and pins, then drives the real resumable `WfcJob` with the adapter's default configuration and retained stock. It compares all resulting assignments with committed seeded outcomes, and independently checks pins and every edge against allowed and forbidden rule rows. This is engine-level evidence: the small test-side parser and translation replace the actual 3D artifact snapshot parser and inference adapter, and no UI, storage or hosted inference transport is exercised. It does not show two repeated executions of each seed, only agreement of each execution with its committed outcome. No solver defect was reproduced.
