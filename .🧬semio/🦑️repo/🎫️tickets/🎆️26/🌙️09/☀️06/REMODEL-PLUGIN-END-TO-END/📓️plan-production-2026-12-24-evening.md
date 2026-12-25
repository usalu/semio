# 🗺️ Plan to production, 2026-12-24 evening

Adds to `📓️session-rules-2026-12-24.md` (its testing, locking, landing and resource rules stay valid). `T` = this folder, `E` = `✳️any/✏️editor`. Coordinator: the main session; it owns the browser component build, `~/.rb/pg`, the delivery to `~/Documents/remodel.semio-tech.com` and the ticket close.

## State at 16:30
- The delivered site works: import, run, video, export, undo, viewer and German journeys passed at 07:44.
- Much finished work is only staged and never compiled: `~/.rb/work/{quality,runtime,tools,tools2}/new`, `~/.rb/work/runtime/{new-camera,new-framework2,new-reload}`.
- Fleet compilation refuses (`no-cut`), so one local build lock, shared with the Nest sessions. Never go around it.

## Tracks
| Track | Staged source | Owns | Done when |
|---|---|---|---|
| engine | `quality/new`, `runtime/new` | `E/⚙️engine`, `E/🧵️reconstruction-session`, `io/🔎️inspection` as consumer | cameras, priors, diagnosis messages, run ends and stored previews compiled, tested, landed; the 16 scenes measured again |
| tools | `tools/new`, `tools2/new`, `runtime/new-framework2`, `runtime/new-camera` (Rust half) | `E/🎭️modes`, panels, `E/🧰️kit`, `E/🎞️mesh-export`, commands, `👁️viewer`, `🚪️io` | presets, guidance, export formats, mesh editing, alignment, region, display modes, camera frusta compiled, tested, landed |
| shell | `runtime/new-reload`, `runtime/new-camera` (TypeScript half) | TypeScript of the shell and the static site | first screen, overlaps, sample capture, reload notice, narrow screens, load time |

## Landing
- Order: whichever track is green first lands; the other merges before its next build. `inspection` crosses both: tools lands the io crate's `inspection` first, engine then turns on storing.
- Land three-way into `~/.rb/work/base` and live, all files of one change in one step. Live carries importer work of g1-m21: keep it.
- Framework changes also go to `~/.rb/rm` (with a backup), because the component is cut from there.
- Write one line per landing at the end of this file.

## Component build
The coordinator builds once both Rust tracks have landed, or at 21:00 with what has landed by then. About 70 minutes, no cargo beside it.

## Defects seen on the delivered site (16:30)
1. Window tabs and the Actions button cover the first line of a window ("No mesh reconstructed yet…", "No photos or video imported yet").
2. The first screen offers no way to try the product without own photos, and no visible call to action in the Model window.
3. Parameter labels are cut off, with no explanation or tooltip visible.
4. `import-large` fails in the console: Frames surface needs 4098 items, limit 4097.
5. `404` for the component wasm under a second path (served from `assets`), one failed request per load.

## Landings
- shell: first-screen sample offer (generic samples manifest, 24 rendered photos) in live and ~/.rb/pg, seen on :60377; the finished-model sample is left out because File > Import Document refuses any non-empty exported document (plugin.document-load.incomplete).
- tools 17:08: io crate of batch one (io::inspection, preview, views; io lib 20/20 green) in work/base and live.
- tools 17:10: batch one (presets, guidance, mesh editing + panel, Export GLB/OBJ/STL/PLY/3MF/LAS, display modes, camera frusta, surface bound, empty states) in work/base and live; lib tests 90/90; editor integration 137/143, six under triage. Live kept g1-m21 versions of 5 diverged editor files (retained-commands, artifact-editor, io-and-commands, editor unit test + limits fixture). Framework export percentage + measures follow in ~/.rb/rm and live.
- shell: live pointer camera TS half landed (live + pg), Rust half by remodel-tools 17:32.
- shell: sample stays at 24 pictures (16 loses the figure); finished-model GLB sample is in the manifest, switched off (FINISHED_MODEL_ENABLED in 🐍️sample-manifest.py) until the component has importModel; after finalize the Model window shows the run preview until the run is dismissed, then an untextured mesh.
- tools 17:43: batch two (alignment, region, face selection/delete, sparse colouring, depth/confidence/match previews, export progress+Cancel, measure follow) and camera Rust in work/base and live. Lib tests 112/112, framework laws 7/7 (camera, progress captions), editor integration: 2 known failures (shared_picker: ~/.rb/rm lacks live reopen behaviour; only_verbs_that_discard: framework marks importArtifactDocument destructive), slow orbit tests still running. Live: retained-commands, artifact-editor, io-and-commands, editor unit test and limits fixture now hold this work plus g1-m21 importModel/importModelFile/exportModel (64 routes, not compiled; base has 61).
- 17:48 engine: run ends (memory ceiling `memoryCeiling`, reason survives replay, lost-photo failure names its stage) in base and live. Session crate 37 pass, 2 fail (turn ceiling under load, synthetic-orbit trace count; both failing before). `Cargo.lock`: session → `semio-framework-trace`. Landed on the tools `placed_instance` hunk without recompiling after it.
- tools 17:49: staged, uncompiled, for the second build: textured display copy for large meshes, layer defaults, destructive law (📓️tools-landing-2026-12-24.md).
- coordinator 18:21: first component build failed at 18:19 on the crate size rule (cmd-workflow 39 of 32 files; editor and kit over too), being split by tools. Both planned builds become one: tools batches, display copy, reload fixes, faster loading, preview and Dismiss, run ends, autosave. Cameras follow only if no scene gets worse. `🐍️full-site-build.sh` now checks the crate sizes first.
- tools 18:33: display change and crate split (new crates remodeling-mesh-export, -mesh-edit, -cmd-view) compile green and are in work/base and live; lib tests 114/114; all remodel crates inside the source boundary (reconstruct near). Editor integration running.
- coordinator 21:04: model import (GLB, glTF, OBJ, PLY, STL; `importModel`, `importModelFile`) in work/base; lib tests 36/36, editor integration running. glTF node transforms in ~/.rb/rm (compiled with the import; own test crate cannot build, blocker g1-m01-38; generation3d cannot build in rm). Not yet in live.
- coordinator 21:30: framework sets reopen-speed, reopen-hydrate, run-trace and the 100,000-operation reader limit stay in ~/.rb/rm for the component (3.37 MB history loads in 24 s instead of 119 s in the unoptimised test build; preview cleared at finalize; Dismiss 6 turns). Editor integration with model import 146 passed, 2 failed (known shared_picker; empty Model window test expects the old body).
- coordinator 25 Dec 00:25: component of 24 Dec evening built (00:19), site staged in `🗑️generated/candidate`. Seen in a browser: starts, sample card, finished model opens textured, autosave stores it. Faults: reopening after reload aborts in RetireHistory after 30 s (framework agent); page looks empty and "saved" while opening (shell); parameter names squeezed by descriptions (shell); empty Model window shows the 3D view as a strip (tools). Automated steps running.
- tools 01:08 (25 Dec): glTF node transforms in live (cad, gis, puzzle, generation3d call swaps UNCOMPILED); io scene-graph law in base+live, uncompiled; empty Model window strip is a renderer matter (shell).
- 25 Dec 01:34: camera package compiled (engine-round-3) but NOT landed: both accuracy laws red (completeness 0.83 and 0.878, bound 0.9; p90 0.21, bound 0.1). Next component goes without it. Run-panel fix (ready-tool): law green. Reopen laws corrected, waiting for a memory grant; trace-retire (quick Dismiss) after them.
- 25 Dec 01:37: reopen laws GREEN (GLB 3 polls, 24 photos 14 polls / 22 s unoptimised, no clean-up poll seen), ready-tool GREEN; both landing in live. Not proven in the browser yet. trace-retire compiling since 01:35.
- 25 Dec 01:50: trace-retire compiled and applied in rm, laws running (red: restore before our component starts). Compile turn released 01:48; order: Nest retry, our site build (queued, without cameras), Nest test build. Native check of the site build now runs through 🐍️granted.sh (memory grant). Next round: camera parts 1 to 5, turn slices, digest-chunk.
- 25 Dec 02:33: trace-retire GREEN (release 132 turns, Dismiss 6 turns, new run 190 turns), stays in rm. Site build restarted 02:28 after no-progress-pg.py was made repeatable (it stopped on live's third watch; recut had put the old command-stall settings into pg, restored).
- 25 Dec 02:40: camera accuracy cause measured: part 3 (region rule) cuts the low far side (completeness 0.878 against 0.994); round 4 = parts 1, 2, 4 with the landed region rule, default lattice never coarser than today. Worktree sync had reset files in live at 00:06/00:11: ShellHost, hub-port-and-document-backbone, two small tools hunks; restored.
- 25 Dec 02:50: site build of 02:28 refused after 18 min: semio-plugin-document-media 77 bytes over 262,144 (reopen-retire docs). Docs shortened, preflight now covers rm with the plugin, store and tool-run crates (554 crates, 0 refusals). Restarted.
