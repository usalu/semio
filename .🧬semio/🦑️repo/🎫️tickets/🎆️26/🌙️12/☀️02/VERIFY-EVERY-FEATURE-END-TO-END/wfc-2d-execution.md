# WFC 2D Editing and Persistence

## Browser component publication

The locked Windows build finished with a fresh 262,071,191-byte production WFC component. Its SHA-256 is `d152ad0de8b829559101e6a19ea19f45ee3880a3737c10244347168359c14e69`, with output timestamp December 3 at 07:06:53 UTC. The observer waited for Cargo to succeed and confirmed that the final target bytes had changed before starting both browser replays. The replays stage separate 2D and 3D sessions and verify each served WebAssembly core before Solve and Finalize. Interaction and viewer outcomes remain open.

The isolated replay configuration now supplies a canonical Vite compiler cache derived from the exact stage name when none is already supplied. An independent React preview run confirmed that a path under ticket scratch is refused by the production Vite configuration. The replay logs remain in ticket scratch and the Vite compiler cache is owned by the repository's products partition.

## Hosted solve and viewer results

The verified 2D and 3D replays both exited zero. The primary browser core was 261,983,914 bytes with SHA-256 `f44cc4c05ba5f713b5dd51360ba7cc0b2b398faa64a8dcd43de1295bc826f055`. Both runs rehashed all three served cores before and after the interactions, and reusing a staged component with an incorrect expected activation hash was refused before browser launch.

The 2D preview automatically finalized in English and German. The sampled tile interiors had the exact authored RGB values in all three slots. The runs changed 195,251 and 199,779 pixels respectively and produced the valid alternating corridor, room, corridor assignment. The visual probe identifies the canvas by the actual React host and measures the composed preview after closing the action menu. It requires two consecutive rendered frames with the expected media and adjacency. The 3D editor independently matched all three authored mesh assignments in English and German. Both Viewer–Editor–Viewer checks passed. The [SQLite oracle](verify-wfc-browser-assignments.mjs) independently checked the captured 2D colors, 2D graph edges, and 3D assignments.

Both Fill tools declare read-only runs, and the shared driver finalizes read-only jobs automatically. The original replay expected a user Finalize action and timed out despite automatic finalization. The corrected replay requires terminal state and actual rendered results.

Both versions still displayed **Initializing domains (1/10)** at finalization and showed no step data on the tested artifact. The generic Tool Runs panel read the old entry fields while the Original path held the current progress in its retained presentation. The source now uses the existing progress projection for the status, bar, announcement, and steps. Its focused native companion regression is running. The successful browser solves used the pre-fix artifact and do not verify the repaired panel.

On 2026-12-02, the WFC 2D SQLite snapshot suite and two-room-corridor example suite ran through `repo tools exec bun -- test` with their explicit paths: 11 tests, 196 assertions, 0 failures.

The corridor example is instantiated, checked for valid references and canonical ordering, pinned, and restored with the inverse mutation. The persistence suite drags its corridor slot, checks the resulting coordinate, applies its inverse, changes a seed, and serializes and reconstructs all four authored examples. It independently opens SQLite output with Bun SQLite, checks integrity, foreign keys, schema and rows, modifies a stored stroke and reads it back through the implementation; it also exercises invalid input, cancellation, per-pixel edits and PNG encoding/decoding via pngjs.

This proves the covered model operations and persistence adapters. The test does not run the WFC solver, mount the editor, or perform a user interaction in the OS host. No product defect was reproduced.

## Browser acceptance for the rebuilt component

The generated playground catalog declares a real wfc2d editor in the same WFC component as wfc3d. The separate 2D preview is a Canvas2d surface. Its Solve action uses the interactive Fill job, and its Viewer has a distinct Board panel. The browser verification now accepts either authored variant and explicitly opens the two-room-corridor example in both. The 2D solve checks localized collapse and finalization, then waits for a stable, same-sized canvas with at least 64 changed pixels against the visibly drawn initial board. The 2D role check opens Board, switches to the Editor Graph, and verifies that switching back restores Board and removes Graph. The 3D solve retains its exact authored assignment comparison.

The preview runner verifies the raw component and each served core. Both variants refused a mismatched raw digest before starting a preview. The scripts parsed and the independent PNG reader is available. The fresh WFC build is still running; neither new hosted 2D result nor new hosted 3D result has been observed from it yet.

## Authored corridor constraint check

The headless replay reads the real TypeScript example builder and applies its pins using the production mutations. An independent exhaustive SQLite enumeration found two legal assignments for the original unpinned corridor. Pinning the center to corridor leaves one assignment, pinning it to room leaves the complementary assignment, and equal pins on adjacent cells leave none. The source explanation claims a unique original arrangement, but the authored document contains no pins and only rules forbidding same-tile adjacency. The measured result concerns the authored constraint set. The native engine replay is still preparing its compiler invocation.

The first native replay compiler rejected all four direct dependencies because their Rust libraries retain metadata stubs. The rebuilt response file pairs each named library with its matching full metadata file and uses the same split-metadata flag as the repository's Cargo compiler checks. All four siblings exist. The retry is in source admission, and the native replay still has no result.

The split metadata resolved the four direct library pairs. Rust still rejected three internal crates during transitive resolution. The compiler's crate-loader trace identifies `serde_derive` with expected suffix `b4a0c1598a6461bb` immediately before the failure. The exact DLL exists in a separate retained output directory outside the library-only search paths. The current replay adds the retained procedural macro directories and uses the repository-pinned Rust LLD. [Rust crate loader](https://github.com/rust-lang/rust/blob/main/compiler/rustc_metadata/src/creader.rs)

The native engine check succeeded after fixing contradictory commits. It checked the real authored corridor with no pins, either center pin, and equal adjacent pins twice per case. The three solvable cases matched the independent enumeration and the conflicting case returned a contradiction. [Runtime red and green evidence](wfc-headless-commit.md)
## Solve and Viewer with the component-emitted descriptor

The refreshed hosted 2D and 3D runs used the same verified raw Wasm, three served cores, emitted semantic descriptor, and activation as the archive replays. The 2D origin on port 6167 and 3D origin on port 6166 each ran the corridor solve in English and German, displayed the solved state, and completed Viewer → Editor → Viewer. Both runners reverified the served cores and exited zero.

The [SQLite verifier](verify-wfc-browser-assignments.mjs) read the four fresh browser results. It checked the exact 3D slot assignments from the authored fixture, the 2D rendered tile colors, and the legal 2D edge relations from the authored corridor. The shared tool-run panel still displayed a stale initializing-stage label with this compiled guest after it reached Finalized. The native regression for the panel projection is a separate active target. [Archive verification](wfc-browser-archive.md)
