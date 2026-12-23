# 📓️ Mesh, texture, export and Model window (2026-12-22)

Goal: a reconstruction ends in a textured mesh of at least 200 000 triangles that the Model window shows and other 3D programs can open.

Paths below are relative to `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/` unless they start with `🧰️`.

## Audit findings, checked and fixed

| Finding | Cause | Change |
|---|---|---|
| Mesh kept only up to 512 vertices and triangles, texture up to 24 576 characters; larger meshes dropped while the run ends Complete | envelopes in the schema and in products | envelopes raised to 1 048 576 vertices and triangles, mesh 64 MiB, raster 32 MiB; texture stored as its own image asset (`texture_asset_id`); leaves published 16 per op; resumable encoding; a mesh that cannot be stored fails the run (`MeshNotStored`, en and de) |
| Atlas 64 px, smoothing and hole filling capped | `MeshPipeline::new_bounded` | clamps removed, atlas at most 2048 px (its PNG still fits the 32 MiB export) |
| Simplification destroyed the surface (kept every n-th triangle), one planar UV projection, baking without occlusion | interactive preparations | resumable quadric edge collapse, chart unwrap with shelf packing, per-view depth test with gutter dilation |
| 512-element guards | pipeline, TSDF extraction, hole fill | raised; repair split no longer scans every face per offender |
| Watertight requirement failed the run | pipeline | an interactive surface that stays open is kept and `is_watertight=false` is reported |
| Texture never read by the window, GLB without material or image | window, GLB writer | window shows a display copy with the texture; GLB carries UVs, one material and the embedded PNG |
| Placeholder cube shown as result | window, results panel, viewer, export | never shown or exported; the window states why there is no mesh |

## Model window

- Shows the result mesh (display copy: at most 20 000 triangles, texture at most 384 px, cached per stored content), sparse and dense clouds with their colours (at most 20 000 points each), camera positions and control points.
- Frames the mesh, else the clouds, else cameras and control points (`fit_json`).
- Without a mesh: a sentence above the 3D view (en, de).
- During a run, cameras and points come from the existing tool-run trace lane.
- Editor and viewer publish the result mesh through the content-addressed scene meshes of the plugin framework (`SceneContent`, `prepare_scene_pages_with_content`): a receiver that asks for content fetches the mesh by key in bounded pages and does not receive it again on camera or layer changes; other receivers get it as paged window resources. Before, the whole mesh sat inline in one publication of at most 128 nodes of about 16 KB. The receiving side in the shell (`🚚️surface-scene-lanes/🧊️content`, `meshContent`) belongs to the framework and was only read, not run here.

## Also changed

- `✏️editor/🎭️modes/📷️capture/🪟️windows/🖼️frames/🦀️.rs`: added the missing `kit` imports of another change, without which the modes crate did not build.
- Sync overwrite of 14:21–14:41: all edits of this task were checked against their marker strings after the restore and are present.

Storage uses remodel's content-addressed leaf store. The framework blob mechanisms (raster blob, `BlobRef`) are not reachable from a run job.

## Needed from owners of other files

1. Engine (`✏️editor/⚙️engine/🏭️reconstruction/🧊️dense-and-meshing-stages`): remove the rescale that fits the surface into 512 elements. `👁️preview-and-products` still takes `point_prefix(512)`.
2. Engine: `terminal_sparse_chunk` should return packed `u8` RGB per point beside `packed_points`, so `results.sparse.colors` can be filled.
3. Run job: trace marker scales (0.01 and 0.05 world units) should follow the scene extent. To frame the view during a run, publish the provisional `results.sparse {points, colors}` and `results.trajectory.poses` into the document as soon as they exist; the window needs no further change for that.
4. Engine: an empty mesh must not end the run as Complete; products still skip an empty mesh.

## Limits

- OBJ and STL export carry no texture.
- A 4096 px atlas would exceed the 32 MiB export cap, so it is clamped to 2048.
- The TypeScript schema twin was edited but not type-checked or tested.
- The layout of the sentence above the 3D view was not checked in a browser.
- The wasm component was not built.

## Filled areas (closing the surface)
- `guarantee_watertight` stays on by default. The pipeline counts the triangles hole filling appends (they stay the last ones through orientation, simplification and unwrapping) and reports their area as a share of the final surface: `filledAreaShare` in the watertight report (absent when nothing was added). The voxel close fallback (not reachable from interactive runs) reports the area growth.
- Filled triangles are not textured: neutral gray (128,128,128), and they no longer occlude views while baking. Which triangles the fill produces is unchanged.
- Shown in the Quality panel (en/de) with a warning from 10 %, and as `filledAreaShare` in the analyze report table. Schema: Rust, TS, JSON schema, GraphQL, proto, SQLite.
- Fixture `🥽️mesh/🧪️tests/🧫️open-box/🔣️.json`: cube with one face missing, share 1/6, the filled face stays neutral although a camera sees it.

## Further fixes
- OBJ/STL import: corner-soup meshes get sequential indices; an import whose arrays do not match its vertices is refused. Test imports OBJ, STL, PLY and GLB, saves, reloads and exports all four.
- Two export tests expected the default placeholder to export; it is refused on purpose, so they now load a document holding a real mesh.
- Mesh unit tests did not compile at HEAD (private atlas helpers, missing imports); viewer unit test missed an import.
- An atlas is at most 2048 px (const assert: one turn can release it). The 4096 choice in the parameter UI is silently clamped.

## Tests
Run from the repo root with `export SEMIO_UNIT_CACHE_REMOTE=off`; `T` is this ticket folder, `P=semio-s-artifact-remodel-remodeling`.

| Command | Result (2026-12-22) |
| --- | --- |
| `sh T/🐍️cargo-multi-test.sh "$P-mesh $P-viewer $P-io $P-modes $P-schema $P"` | io 5/0, modes 7/0, schema 2/0, viewer 6/0, mesh 48 passed 1 failed; the root package failed one SQLite width law in this run |
| `sh T/🐍️cargo-multi-test.sh $P` (after the fixture fix) | 44 passed, 0 failed |
| `sh T/🐍️cargo-editor-test.sh export_media checked_mesh filled_share a_large_mesh panels::quality` | 5 passed, 0 failed |
| `sh T/🐍️cargo-direct-test.sh $P-session mesh_publication_tests` | 2 passed, 0 failed (about 18:00, before the filled-area change) |
| `bun test` on `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts` | 27 passed, 0 failed |
| `bun test` on `🧬️schema/🧪️tests/🧩️suite/🟦️.ts` and `🚪️io/📝️text/📸️snapshot/🔣️json/🧪️tests/🔣️transport/🟦️.ts` | 1381 passed, 0 failed |

Open:
- The one mesh failure is `accepted_tsdf_extraction_steps_stay_below_hard_ceiling` ("TSDF extraction failed to terminate" within 20,000 one-item steps), in the surface extraction; handed to its owner by the coordinator.
- `semio-framework-mesh-engine textured_mesh` (the GLB material and image check inside the framework) never compiled in my runs because of unrelated framework breakage; the coordinator queued the whole mesh-engine library test.
- Not verified: wasm component, browser layout, a real reconstruction run that closes holes. TypeScript was tested with bun, not type-checked as a whole.

## Limits and requests for other owners
- Parameter UI offers a 4096 px atlas that is silently clamped to 2048.
- OBJ and STL export carry no texture; OBJ and GLB import take only the first mesh primitive.
- Engine and run job (not mine): remove the 512 point and vertex rescale in the dense and meshing stages, deliver sparse colours per point, publish provisional sparse cloud and trajectory during the run, and never end a run with an empty mesh as Complete.

## Second round: the items listed for other owners

1. **512 cap**: already gone in the dense and meshing stages (lattice chosen from the cloud, frame scaled to unit RMS radius). The only `point_prefix(512)` left is the test-only `sparse_preview`. Leaf-size limits announce themselves (`sparseCapped`, `denseTraceCapped`).
2. **Point colours**: nearest pixel per keypoint at description time, per-channel median over the observations in registered frames. Stored as asset `sparse-colours` (RGB content leaves; one inline op would not fit a tick for large clouds) and read through `sparse_cloud_colours` by the Model window and the PLY export. Imported clouds keep inline `colors`. Fixture `🏭️reconstruction/🧪️tests/🧫️fixtures/🎨️point-colours.json`, oracle d3-array (`🎨️point-colours/🟦️.ts`, 1 pass).
3. **Provisional view**: `replace-sparse` (at most 4096 points, sampled) and `replace-trajectory` (at most 256 cameras) at 2 registered cameras, at each doubling and when the dense stage starts. Positions are those at triangulation/registration time (bundle adjustment moves them slightly); no colours until the run ends. With an older mesh still in the document the window keeps framing that mesh.
4. **No mesh**: the run now faults (`resultWithoutMesh`, danger, en/de) and its provisional changes are discarded, instead of completing. No camera: `noCameraRegistered` (by aa985). The reported stage no longer jumps back from texturing to surface.
5. **4096 px atlas**: option removed (an uncompressed 4096² atlas is 64 MiB, above the 32 MiB raster and GLB caps). Schema maximum 2048; a larger stored value fails the mesh pipeline with a message instead of shrinking.
6. **Import**: all primitives of all meshes (`🚪️io/🧩️primitive-merge`). Differing textures and material colours are packed into one atlas (at most 2048 px). Limits: packing needs PNG textures (a single JPEG texture still passes through), UVs outside 0..1 are clamped when packed, material colours without any texture become vertex colours, which the framework GLB export does not write.

### Also done

- A run that places fewer than half of its accepted photos warns (`fewCamerasPlaced`, code 42, en/de).
- The 4096/8192 slider snaps of `textureSize` are gone (maximum 2048); law `🧬️schema/🧪️tests/📏️snaps` (ajv).
- Run fixture `🧵️reconstruction-session/🧪️tests/🧫️fixtures/🔣️.json` re-recorded; the reported stage never goes back.

### Checks of the second round

- `sh "T/🐍️cargo-multi-test.sh" "<reconstruct session io mesh>" colour mixed_calibrations view_ preview run_definition a_surface_without a_single_photo a_run_closes provisional every_primitive textured semio_mesh an_atlas_beyond`: 17 pass, 0 fail.
- session, `print_run_fixture_cases a_single_unit a_resumed a_silent revalidate cancel enabled_motion the_provisional_result --include-ignored`: 11 pass, 0 fail.
- session `the_run_matches_the_language_neutral_fixture`: 1 pass; `places_fewer run_definition`: 2 pass.
- editor target `history_edit`: 4 pass; `action_bridge export_media panels::quality`: 4 pass.
- bun schema suite with point colours: 1381 pass; snaps law: 1 pass.
- Not run: the whole session and editor suites, the wasm component, a browser check.

## Third round (2026-12-23): live findings, stored size and the blank Model window

Live run (22:03 build): 156,362 triangles; mesh 1,302 leaves / 5.3 MB (~100 s to receive), texture 16.8 MB raw RGBA; then the Model window went blank with a surface credit fault.

### Changed

- **Texture**: stored as JPEG quality 92, encoded in bounded steps (`JpgBoundedEncoder` in the stdio JPEG encoder, bytes identical to the one-shot encoder). The baked atlas is opaque and photographic, so there is no PNG comparison; imported textures keep their encoding. GLB export embeds the stored bytes with their mime type; the Model window, previews, io and `paintTextureUrl` accept PNG and JPEG.
- **Atlas size**: smallest of 256, 512, 1024, 2048 (up to the set maximum) whose texel is no larger than a photo pixel at the mesh centre.
- **Mesh leaves**: packed tags (`0x80 | field`): positions u16 in the box (24-byte header per leaf), normals octahedral 2×i8, indices u32 base plus i16 offsets, UVs u16. A field that does not fit its packed form stays 32-bit. Rust decoder, random-access export index and TypeScript validator agree on shared vectors (`📸️snapshot/🕸️mesh-handles/🧫️fixtures`).
- **Blank window**: without the receiver's window-resource marker the window sent the whole preview inline, and a preview that keeps charts apart could stay far above 20,000 triangles. Now that path carries an untextured vertex-coloured sketch of at most 2,000 triangles and clouds of at most 2,000 points; a textured preview that cannot be reduced enough falls back to the sketch too. Editor and viewer window alike.

### Checks

- `sh "T/🐍️cargo-multi-test.sh" "<mesh session io modes editor>" interchange texture mesh_publication textured_mesh preview window mesh_export packed_leaves running_reconstruction published_through packed_leaf`: io 5/0, mesh 4/0, modes 6/0 (window budget law for running and finished result, under a quarter of max_items and max_bytes), editor 7/0, session 2/1 (GLB mime, frozen framework lacked the change).
- `sh "T/🐍️offer-framework.sh" …/🧊️stream/🦀️.rs`: kept; then session `mesh_publication`: 3/0.
- session `mesh_publication the_run_matches` and reconstruction run laws: the run fixture was re-recorded (only fewer `append-content` ops: orbit-short 5→4, synthetic-orbit 9→7, and the total op count of the last step); `the_run_matches_the_language_neutral_fixture`: 1/0; the other three filtered run laws of that call passed (3/0).
- mesh `texel_density` (atlas size law): 1/0.
- TypeScript schema suite, `-t=packed` (vitest): 10/0.
- Not run: the framework `mesh-engine` tests and the whole session and editor suites.

### Limits and not verified

- No browser or wasm run. The leaf sizes are estimates (mesh about 2.2 MB, texture about 0.3 MB); the index field stays 32-bit for the whole mesh if one leaf's index span exceeds 65,535.
- Why the React shell's scene-support marker was missing in the live run is not determined; the window is now bounded either way.
- No two-stage first picture (coarse data plus full content) while resources load.
- `decimate_target_triangles` defaults to 200,000; QEM only runs above the target, so 156,362 triangles are not decimated. Default unchanged.
- The provisional preview is not newer than 22:03: that build already publishes it, from 2 registered cameras on; during feature detection and matching the window is empty.

## Fourth round: the Model window live (playground 60345, 00:32 component)

- **The window-resource marker is not missing.** Every window render the React shell sends carries it: logged resource-page requests came back for the point lane (208,295 bytes) and the mesh content (2,029,824 bytes). The earlier statement that it was missing was a wrong inference.
- **Empty window during a run.** The run's progress scopes named only `framework.body.toolRun`, never a window body (236 of 246 scopes in an 8-photo run), because `reconstruction_run_definition` declared `windows: Vec::new()`. It now declares the Model and Frames windows (schema table `x-semio-toolRun.windows`, test `every_tick_refreshes_the_windows_that_show_the_run`). Needs a new component; not verified live. The framework's fallback (windows that echoed a trace cursor, `trace_windows`) also ended up empty after the first window render; why is open.
- **Completed run.** The 00:32 component then faulted the Model window with `items 4098 > 4097, bytes 7,381,200`. The component predates the bounded inline view data; which of its renders inlined the whole mesh was not established.
- **Surface limits.** A receiver that takes pages but no resource content got the full preview inlined and then paged: one 128 KB page alone costs about 1,024 items, whatever the mesh size. It now gets the coarse inline mesh.  `a_finished_and_a_running_reconstruction_stay_far_inside_the_surface_limits` passes.
- **Law across the border.** `scene-paging/🧪️tests` holds the request and the exact view each surface receives; the TypeScript test checks what the shell encodes (oracle: sqlite through Python), the Rust test `the_view_the_shell_sends_a_window_admits_scene_pages_and_content` reads the same views in the guest.
- **Mesh test.** `interactive_pipeline_keeps_a_large_surface_…` assumed a 512 px atlas; the atlas is now chosen by texel density (256 here). The product uses the chosen size everywhere; only the test changed.

Tests of this round (repo root, `SEMIO_UNIT_CACHE_REMOTE=off`, `T` = this ticket folder):

| Command | Result |
|---|---|
| `sh T/🐍️cargo-editor-test.sh stay_far_inside the_view_the_shell a_large_mesh_is_published` | 3 passed |
| `sh T/🐍️cargo-direct-test.sh semio-s-artifact-remodel-remodeling-modes every_tick` | 1 passed |
| `sh T/🐍️cargo-direct-test.sh semio-s-artifact-remodel-remodeling-mesh interactive_pipeline_keeps_a_large` | 1 passed |
| `sh T/🐍️cargo-direct-test.sh semio-s-artifact-remodel-remodeling-session a_run_` | 5 passed |
| `sh T/🐍️cargo-direct-test.sh semio-s-artifact-remodel-remodeling-session the_run_` (includes the run fixture) | 4 passed, 1 ignored |
| `bun test …/🔌️PluginRuntime/🚚️scene-paging/🧪️tests/🟦️.test.ts` in `~/.rb/pg` | 2 passed; the live tree fails to load `📡️replication/…/🫧️blob/🟦️.ts`, which does not exist there |

Temporary debug logging in `~/.rb/pg` is removed and the scene-paging tests there are back to their committed state.

## Fifth round: saving a large result (finalize progress and speed)

### Where the time went
`sample` of the finalize phase (22 ops x 64 KB, debug): the causal message was encoded in 64-byte steps, each its own receiving turn, and the encoded operation pages were returned one byte per step.

### Changes
- `🧵️operation-wire/📤️edit`, `🧳️original`, `📤️edit/🧳️custody`: one step chains every following action that allocates and releases nothing until the offered copy grant is spent (at most one output page per step).
- `📦️output`: copies page runs (`extend_reserved_from_slice`, new `read`), returns a whole page tail per step (`PagedList::drop_page_tail`).
- `⚙️engine/🧳️bundle/📤️message`: the fixed 64-step loop now runs until the item grant is used; the copy grant is the caller's, not the quote.
- Progress: `ArtifactStoreBatchPublication::saving_progress` (fold, canonical count, canonical hash, message; four equal passes over the retained wire bytes), `ToolRunSaving` on the finalize owner; presence and the Run panel report it while `finalizing`; new label `savingValueText` (en `Saving … {pct} %`, de `Wird gespeichert … {pct} %`) in Rust, TypeScript, fixture and schema. `pump_run` needs no change: it compares presence, which now moves.

### Measurements (debug test build, `🐍️scripted-finalize.sh`)
| case | before | after |
| --- | --- | --- |
| 22,16,4096 (1.4 MB) | 30.6 s (coordinator), 21.8 s (own run) | 5.9 s |
| 60,16,4096 (3.9 MB) | not measured | 19.0 s |
| 75,16,4096 (4.8 MB) | over 7 min | refused: `sync.edit-too-large` |

The 75-op refusal is the Store's `CANONICAL_EDIT_MAXIMUM_BYTES` (16 MiB of canonical JSON), which arrived with the live seal file. Byte chunks are about 3.6 times larger as canonical JSON, so about 4.4 MB of content is the most one finalize can save. This needs a decision by the owner of that limit, or a finalize that publishes several edits.
No release or component time was measured.

### Not run
The framework unit tests (new wide-grant causal-bytes law in `📤️edit/🧪️.rs`, `saving_progress_follows_the_shared_cases_and_never_retreats`) need dev-dependencies that are not in the local Cargo cache (`adler2` download refused by `--offline`); they have never been compiled. `saving-cases.test.ts` (SQLite oracle) passes 1/1.

The first run of the finalize progress assertion failed with no byte reports: the bytes were counted at `ToolRunEntry::apply_tick`, which mutating original ticks never pass. The total now comes from the retained wire rows (`ToolRunOperations::wire_bytes`) when Finalize prepares the publication, and `ToolRunEntry::payload_bytes` is gone.

`sh "$T/🐍️cargo-editor-test.sh" reconstructs_the_synthetic_orbit_against_ground_truth --nocapture`: 1 passed, 0 failed (1513 s, other builds running), including the assertion that finalizing presence reports rising bytes. The timings above predate this last change.
`bun test ⏯️tool-run/🧪️tests/🧪️conformance/🟦️.ts`: 27 passed, 1 failed ("schema oracle original presentation slot keeps previous root readable through private publication"); not checked against the state before my label.

### ToolRuns close after a finalized reconstruction (read only, no cargo)
The 263,749-turn close (about 15.9 million items, rung `ToolRuns` throughout) is in `editor-all.log`, a run that ended at 06:03 and whose framework copy predates the page-tail retirement: `ArtifactPreparedOperationOutput::close_paged_one` then popped one byte per step. The close effect receives the turn's whole remaining grant (`close_original_admission`), not the one-byte quote, so `drop_page_tail` now takes a page per step. `reconstructs_the_synthetic_orbit_against_ground_truth`, which closes its app, passed on the fixed copy (07:10). No further code change. Not re-run: `a_finalized_reconstruction_is_one_undoable_edit`; turns and copies of the fixed close were not measured.

### Bun conformance failure "original presentation slot…"
Not caused by the saving label: at HEAD the slot fixture already carried `terminalViews`, which its schema (`additionalProperties: false`) did not declare. Added it to `📊️progress/🪟️presentation/🗃️slot/🧬️schema/🔣️.json`; `bun test ⏯️tool-run/🧪️tests/🧪️conformance/🟦️.ts`: 28 passed, 0 failed.

## Blank Model window, counters, fault and trace rows (2026-12-23)

- **Blank Model window.** The content carrier and the inline lanes of a scene surface are now budgeted with the real census (nodes, items, bytes together); a view that still does not fit is shown coarser with an en/de note. Law `the_window_reconciles_whatever_the_size_of_the_result` (1k, 100k, 1M triangles, with and without points, cameras, texture, including the content-page publication): 1 passed, 0 failed.
- **Counters.** The count is headed by the unit ("Decisions: 1"), with a gap; the empty "Attempts" tree is left out.
- **Full editor suite** (`sh T/🐍️cargo-editor-test.sh ""`): 124 passed, 2 failed, 4 ignored, before the changes below.
  - `shared_picker_switches_load_distinct_snapshots_without_history_edits`: **needs the live framework**. It expects the undoable document load (`keep_load_effect`), which exists only in the live tree and not in the frozen `~/.rb/rm`. No remodel bug; the law is unchanged. The suite counts as green apart from it.
  - `an_unregistrable_capture_completes_without_cameras`: the tool-run driver refused every job `Fault` outcome. It now receives it and keeps the run's progress and reason. Verified: the law passes (rerun of the two failures: 1 passed, 1 failed = the picker).
- **Raw "{0} and {1}" trace rows.** `tool_run_format` (Rust and TypeScript) drops a `[…]` part whose placeholder has no value; the traced remodel reasons use it. Law `every_traced_reason_reads_complete_without_arguments` (en, de) and new rows in the tool-run lifecycle fixture. Not yet run.
- **Scripted Finalize 75,16,4096** (`sh T/🐍️scripted-finalize.sh 75,16,4096`, debug build, last compiling remodel sources): finalized in 3.04 s, 1 passed, 0 failed (refused with `sync.edit-too-large` under the 16 MiB limit before).

## Blank Model window after finalize, second cause: the trace lane (2026-12-23)

**Cause.** After a window has rendered its scene, the host appends the run's `toolRunTrace` lane to the surface (`inject_tool_run_trace_lane`, up to one delta of 262,144 bytes, base64url). The surface budget (`SceneRoom`) did not count it, so inline lanes and content pages filled the credits and the lane overdrew them. A new window has no trace cursor and gets the whole delta again, hence the identical fault on reopen. The first law rendered without the trace and passed.

**Fix.** `🔌️plugin/🪟️window/🦀️.rs`: every scene kind with a trace lane (World3d, Canvas2d, Board2d) reserves the longest lane (`TOOL_RUN_TRACE_LANE_TEXT_BYTES`) before inline lanes and content pages are admitted. Content then arrives over more publications.

**Law.** `every_content_page_arrives_beside_the_trace_of_the_run` (Model window unit tests): full trace lane injected, every publication reconciled, pages requested until all bytes arrived.

| Run (`sh T/🐍️content-page-law.sh`, filters `every_content_page_arrives the_window_reconciles`) | Result |
| --- | --- |
| without the reservation | 1 passed, 1 failed: `publication 1: Credits { nodes: 60, items: 4098, bytes: 7840211 }` (live: nodes 62, items 4098, bytes 7605269) |
| with the reservation | 2 passed, 0 failed |

The law reconciles each publication freshly (the reopened-window case). It does not diff a publication against the acknowledged previous one.

**Receiver.** `🗣️Interpreter/🟦️.tsx` suite (`repo test-file`): 258 passed, including "reads a content of several pages and several resources page by page" and the content mesh drawn by the World3d host.

## "No data" at the bottom of the Run panel

The Attempts tree held bare tree items. The React tree shows only `treeSection` children, so it painted the empty status "No data" instead of the rows. The rows now sit in one "Attempts"/"Versuche" section (`🔌️plugin/⏯️tool-run/🪧️panel-groups/🦀️.rs`; the part-1 panel law reads the section). Compiles in the editor build; the part-1 panel law was not run.

Further checks: `sh T/🐍️window-scene-law.sh` (window crate, filter `scene`, in `~/.rb/rm`) 10 passed, 0 failed. `repo test-file …/🗣️Interpreter/🟦️.tsx` 259 passed, including the new "assembles the pages of a content beside a full trace lane and draws the mesh"; the TypeScript host needs no change. The whole set is in `~/.rb/rm`.

Missing texture on the synthetic-orbit GLB: handed to agent a34d76. Left from me: `texture_enabled = true` in the example (regeneration code and `🖼️assets/🗣️.dsl.semio`) and an export assertion in `reconstructs_the_synthetic_orbit_against_ground_truth`, not compiled or run.

## ToolRun receipt trap (`ToolRun original receipt has no unchanged granted transport slot`)

Cause (by reading): `drive_turn` posts every effect of the tool-run drive as one receipt and checked it against the credit quoted at the start of the whole publication call. The ledger made any excess, a quote without depth, or an occupied slot terminal, although the context had already admitted each effect.

Change (`🔌️plugin/⏯️tool-run`, live and `~/.rb/rm`): `cover_receipt` widens each axis of the slot to max(quote, posted), depth at least 1, and a further effect before collection joins the uncollected receipt. When the quote is exceeded, `drive_turn` prints progress, quote and `retained_axes_text` under runtime diagnostics.

Numbers from the law: quote 65536 copy bytes / posted 65536 keeps the slot; posted 65537 widens copy to 65537; quote 0 items / posted 3 widens items to 3; two receipts of 32768 bytes join to 65536.

| Command | Result |
| --- | --- |
| `bun test "./…/📒️driver-and-ledger/🧪️tests/🟦️.ts"` (ajv, sqlite oracle) | 1 pass, 0 fail |
| `sh T/🐍️receipt-cover-law.sh <cover.py>` (`-p semio-plugin-tool-run --lib -- receipt_is_covered`) | 1 passed, 0 failed, 23 filtered |

Other places on the publication path where a changed size or slot is terminal:

| Place | Can it happen? |
| --- | --- |
| `ToolRunLedger::retain_original_receipt` (excess, depth 0, occupied) | Yes; fixed |
| `collect_original_publication_receipts`: receipt slot larger than `receiving.grant` | The widened slot stays within posted effects, which the receiving grant admitted; unchanged |
| Same, without a receiving scope: checked against the collector's live grant | Not seen on the tool path; unchanged |
| Same: exactly one receipt family per receiving scope | `drive_turn` returns after a tool turn; unchanged |
| `drive_tool_run_turn` final `consume_retained` of an unposted receipt | Helpers fund against a snapshot taken before any further consumption on the paths read; unchanged |
| Publication acknowledgement lost, digest wait, retirement above the turn ceiling | Untouched-turn or lost-owner faults, not size changes; unchanged |

Not verified: the trap was not reproduced natively (the probe ran the engine reconstruction test, which does not enter the plugin turn), and the fix has not run in a component. It needs a cut and a journey run with the Tasks panel open through dense stereo.
