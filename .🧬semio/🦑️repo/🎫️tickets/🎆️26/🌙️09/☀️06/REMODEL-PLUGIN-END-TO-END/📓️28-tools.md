# 28 tools: QA items 3, 4, 16 to 20, 26, 28, mesh tools

A = `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any`, OS = `🧰️framework/🛍️products/💻️os/🔨️modules`, UI = `OS/📺️renderer/🧑‍🎨engine/🧱️elements`.

Plugin and framework Rust: same hunks in R and L; not compiled in L. Shell: P and L unless stated. Coordinator build 4 (wasm component, exit 0) compiled the plugin crates with my changes except the later contact sheet (`frames/🦀️.rs`) and the later tests, which are NOT compiled. Candidate 51701 predates all of it, so no Rust change was seen running. No shell change was checked in a browser.

## Results per item

| Item | State |
|---|---|
| 3 colours | Dense view colours are kept per view, each fused point takes the median over the views that see it, stored as asset `dense-colours`; view, PLY/LAS export, semio cloud and crop read it. Sparse colours already existed. Independent check prepared, NOT run: editor test `point_cloud_exports_carry_the_stored_dense_colours` (fixture `🎨️cloud-colours.json`) writes PLY and LAS into `$SEMIO_CLOUD_DUMP`; `bun T/🟦️read-cloud-colours.ts <folder> <fixture>` reads them with three.js PLYLoader and a LAS record walk. |
| 4 undo/redo/Escape | `undo`/`redo` abort a pending mutating run whose reconfigure policy is Restart (mesh edit), not the reconstruction. Escape is bound to `faceSelection cancel`, which sends `toolRunAbort {pendingEdit}`. With a face utility armed, the first Escape only disarms it. No test of the abort path. |
| 16 light, Fit, F | P: the three fixed directional lights are one camera-following light. L: a small camera light added to its rig. "Fit" button and key F (canvas fit keys). Display modes not re-checked. On 51701 the finished sample was already upright, fitted and readable from the sides tried. |
| 17 measure | Armed Measure picks two surface points, draws a dimension with the distance in the Align unit, "Clear measurement" and "Use as known length". |
| 18 click | A click selects the connected patch (16 px, within 60 degrees). On 51701 a click already selects one triangle. |
| 19 media list | Photos section: name, state (used, not yet, excluded, rejected and why), include/exclude, remove; excluded photos (asset `excluded-photos`) are skipped by the next run. Thumbnails: an "All photos" contact sheet in the Frames window (excluded crossed out, rejected struck once); written after build 4, not compiled, not seen. The Media list itself has no pictures. |
| 20 import | P only: task label `n/total · name`, one report with every distinct refusal plus how many photos were reduced. L has a different import path and only the pure module. |
| 26 | Parameters and Mesh rows show their explanation as text; only Ingest is open, other groups are collapsed under "Advanced". Align panel rows unchanged. Some German labels shortened. Not seen rendered. |
| 28 | Frames, Mesh, Structure from Motion, Feature, Matching, Dense, Stream German strings replaced. |
| mesh tools | Measured on 51701, finished sample: simplify 12986 to 2999 and finalize; smooth; fill holes (1 opening left, too large for the default); keep largest (nothing to remove): all work. Crop failed with "settings are not valid" without a region, and no region could be proposed without a sparse cloud. Fixed in source: propose falls back to mesh corners, the Mesh panel says a region is needed. |

Also seen, not fixed (run panel, "flow"): after Finalize the panel still says "Preview ready; finalize to keep it".

## Changed files

- A/🧬️schema/📸️snapshot: `🦀️.rs`, `🧩️asset-handles-and-durable-content/🦀️.rs`
- A/✏️editor/⚙️engine/🏭️reconstruction: `🏗️engine-core`, `🧊️dense-and-meshing-stages`, tests (`🎨️dense-colours.json`, `🎨️point-colours/🟦️.ts`, `🔬️terminal-sparse-chunk`)
- A/✏️editor/🧵️reconstruction-session: `🦀️.rs`, `🏃️run-job`, `🎁️products-and-outbox`, `🔑️trace-checkpoint-and-ingestion`
- A/✏️editor: `🎞️mesh-export/📦️file-work`, `✂️mesh-edit-session/☁️cloud-crop`, `🔺️face-commands`, `🧰️kit/🔺️face-selection` (+tests), `🧰️kit/🧭️align-edits`, `🧰️kit/🎚️params`, `🎮️commands/📐️align`, new `🎮️commands/🖼️photos`, `📥️ingest` crate root, `🦀️.rs`, `🔌️io-and-commands`, `🚧️retained-commands`, `🎛️artifact-editor`, `📜️manifest`, `🌉️action-bridge`, `🗣️terminology`, `📌️panels/{🗂️media,⚙️parameters,✂️mesh,📐️align}`, `🎭️modes/🧊️model/🪟️windows/🧊️model` (+tests, `📏️distances`)
- A/🚪️io: `🦀️.rs`, `🔎️preview/🦀️.rs`
- OS/🔌️plugin: `⏯️tool-run/📒️driver-and-ledger`, `⏯️tool-run/🧵️instance/🚀️action-dispatch-and-start`, `🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes`
- UI: `🌐️World3dHost/{🟦️.tsx,🔍️view-fit,🔦️headlight (new),☀️lighting (L)}`, `📐️Canvas2dHost/🧭️navigation`, `🛠️ShellHelpers/🎞️media-import/🧾️import-report (new)`, `🏛️ShellHost/⚡️host-effects/📥️document-load-effects` (P), `📤️document-transfer-tabs/🔶️scope` (P)

## Tests run

Run and passing: bun tests for face-selection fixture (three.js), sparse and dense point colours (d3-array), distance texts (Intl), sheet grid (d3-scale), headlight vectors (three.js basis), import report (3); vitest canvas keyboard ownership with F and world lighting (75).

Not run: every Rust test (`a_dense_point_colour_is_the_median_over_the_views_that_see_it`, `a_click_patch_stays_connected_near_and_facing_alike`, `two_picked_points_are_measured_and_drawn`, `the_sheet_places_every_picture_on_a_centred_grid`, the colour export test). No test exists for the undo/Escape abort, the photo toggle/remove commands, the excluded-photo skip or the mesh-corner region proposal. Route-count assertions in the editor unit tests may need the two new commands.

Three P document-load tests fail before reaching my code (`naturalFileActionV1` reads `actions` of a mock app).

Also changed: a one-line borrow fix in flow's `🏗️run-view/🦀️.rs` that blocked the build.
