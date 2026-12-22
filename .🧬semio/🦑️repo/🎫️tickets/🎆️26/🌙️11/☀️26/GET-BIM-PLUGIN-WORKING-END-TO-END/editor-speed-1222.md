# 🏎️ BIM editor reaction speed in the browser, 2026-12-22

Read-only audit. No source edited, nothing built or run.

Paths: `S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`, `F` = `🧰️framework`, `P` = `F/🛍️products/💻️os/🔨️modules/🔌️plugin`, `H` = `F/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`.

## Numbers

Measured, from `🗑️generated/acceptance-1797938189757-1f27fae9` (component profile `prototype`, built **before** the once-per-window page preparation):

| Fact | Value |
| --- | --- |
| World mesh text, house / office | 21,019,785 / 11,541,197 characters |
| 128 KiB pages of that text | 161 / 89 |
| Office section lane | 738,856 bytes (6 pages) |
| One page cycle, house viewer (`recentTurns`, 40 samples) | guest `surface-visible` turn 321 ms mean, 330 max; host refresh 343 ms mean, 784 max; patch install 12 ms mean |
| First trace mark after load | house memory warning at 52.8 s (not a load time, but consistent with 161 x 0.33 s); office reaches Window Options at 51.8 s |

There is no browser timing for hover, pointer move, commit, selection or storey switch. There is no BIM bench. The latency suite `E/🧵️gestures/🧪️tests/⏱️latency` (budgets: move p95 4 ms, commit p95 16 ms) has never been run (`tool-latency-suite.md`: no baseline). Everything else below is read from code; durations not in the table are estimates.

The 321 ms turn rebuilt the whole scene for every page, so it is a good figure for **one world scene rebuild of the house in the prototype profile** (inference: the turn also contains publication). The cost of a page turn that hits the new slot is not known (estimate 10-60 ms).

## What happens per event

n = elements, S = storeys, M = mesh bytes, W = walls.

### Hover, no tool

- **Plan.** `H/📐️Canvas2dHost/🗂️layers-session/🟦️.ts` `pointerMove` calls `lane.offer` also without a press, and `H/🏛️ShellHost/🎯️input-ledger/🟦️.ts` `offer` queues it with no active gesture. So every move (one in flight, coalesced) is a guest `canvasPointerMove`. The guest emits `Emit::default()`, whose scope is `Full`. I found no `interactionHover` in the canvas host, so I could not find any visible result of such a move with the select tool.
- **3D.** The host raycasts locally and publishes presence. `interactionHover` goes to the guest only when the hovered element changes (`H/🌐️World3dHost/👇️hover-and-placement/🔶️active-utility/🟦️.ts:106-118`).
- **Guest on a hover change.** Resolve topology (`E/🕹️interaction/🦀️.rs:63-116`, O(S x kinds x n + n x openings), memoised per store and config generation), validate, record a history command, answer a `Partial` scope of every window with the `elements` domain (`F/🔨️modules/🛂️manifest/🕹️actions/🕹️interaction-verbs/🦀️.rs:103-114`: plan, world, section, sheet, schedule).
  - Plan: `LayerKey` contains hover (`E/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs:165-181`): the static layer is rebuilt, O(plan records).
  - World: `SceneKey` contains hover (`…/🧊️world/🦀️.rs:246-260`): full rebuild, O(n + M), about 0.3 s house. The mesh lane comes out byte-identical and is not fetched again.
  - Section: no hover in its key, slot hit. Schedule: rebuilt, O(n).

### Pointer move during a wall chain or a move of the selection

- Guest tool step: cheap by construction. Snap and pick use grids kept per revision (`perf-gestures.md`), at most 8 samples per batch (`E/🧵️gestures/🦀️.rs` `TRAIL_MAXIMUM`), inference read is O(1) by revision stamp (`S/🧬️schema/💡️inferences/🕸️model-graph/📡️session` `begin_sync_at`). Ghosts are O(selection).
- Refresh: `Full` scope (`P/📜️declaration/📨️emission/🦀️.rs:86,150`; BIM sets no narrower scope except for operation progress, `E/🖥️play-app/🦀️.rs:320-322`). So each move re-renders every window, every requested panel, engagements and measures (`H/🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts:474-491`). The host hash check removes wire payload only after the guest has rendered.
  - Plan: layer reused, overlay encoded, whole `layers` string concatenated and re-parsed by the host: O(plan records).
  - World: slot hit, one 128 KiB page copied again. Section: slot hit unless it shows the preview. Schedule and panels: rebuilt, O(n).
- **3D window.** The preview is part of the world `SceneKey`, so a 3D move would rebuild the whole scene. Today it does not happen for another reason: the BIM scene never sets `engagementSessionActive` (`P/🪟️window-kits/🌍️world3d/🦀️.rs:477-491`, no BIM caller adds it), and the host sends `worldPointerDown/Move` only when it is set (`H/🌐️World3dHost/👆️pointer-and-drop/🔶️active-utility/🟦️.ts:93,139`). By reading, **drawing in 3D is not reachable in the browser** and a left drag orbits. Not verified in a browser.

### Commit one wall

1. Command: `record_mutations` costs one diff (`E/🗃️io-and-retained-commands/🦀️.rs:94`).
2. Store publish, selection revalidation, topology rebuilt for the new generation.
3. Inference: one O(n) snapshot compare, then the whole plan is walked and sorted every run (`…/🧭️plan/🦀️.rs` `build`, plus a per-storey wall touch sweep). Recompute is incremental (dirty check and digests per node; `🧪️tests/📈️incremental` asserts counts). But all 36 node kinds are wanted (`kinds::ALL`), so storey-wide and model-wide products (rooms, plan and view linework, annotations, schedules, totals, clashes, sheets, energy) are recomputed on the commit path when a parent moved, whether or not a window shows them. Time not known.
4. Refresh: `Full`. All windows and panels.
5. World: new revision, so the whole mesh text is rebuilt and serialised (no per-element cache). Segments are cut at fixed 4 MiB offsets (`P/🪟️window/🦀️.rs:277-300`), so one inserted mesh changes every later segment key.
6. Host: the lane hash changed, so `useSceneResourceTexts` reads **every** page again, one per guest turn (`H/🗣️Interpreter/🚚️surface-scene-lanes/⚛️receive/🟦️.ts`). There is no reuse of unchanged segments or meshes.
7. **While it reads, the 3D view is removed**: `H/🗣️Interpreter/🖼️surface-views/🟦️.tsx` `PagedSurfaceView` returns `<progress>` instead of the scene host. On remount the WebGL scene is new, so `advanceWorldMeshResidency` (which would keep unchanged meshes by wire text) starts empty. Unchanged meshes are sent, parsed and uploaded again.

Commit visible in 3D on the house: about 55 s with the measured page cycle, estimate 2-10 s if a slot hit costs 10-60 ms. Budget: 100 ms.

### Open, storey switch, orbit, selection

- **Open.** Full inference of all kinds, then 161 (house) or 89 (office) sequential page turns before the 3D view exists.
- **Storey switch.** `set-view` answers `Full`. Plan: only its layer is rebuilt. A world window that isolates a storey gets a new mesh set, so all its pages are fetched again behind the progress bar (estimate one third of the open time for a three-storey house).
- **Orbit.** Rendering is local. 800 ms after it stops (`CAMERA_SYNC_DEBOUNCE_MS`) the host sends `setCamera`. Yes, orbit calls the guest: the camera is in the world `SceneKey` (about 0.3 s rebuild house) and the scope is `Full`. Meshes are not fetched again. The guest is single threaded, so input waits behind this turn.
- **Selection.** `interactionSelect` refreshes element windows, all panels and measures. World rebuilds (about 0.3 s), instances travel inline (estimate; if they exceed one page, the progress bar appears). Section changes its drawing text, so its lane is fetched again behind a progress bar (office 6 pages).

## Hot spots, ranked by effect on felt speed

| # | Cause | Fix | Files | Size | Risk | Measure |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | The 3D (and section) view is replaced by a progress bar while a changed lane is paged, then remounted | Keep the last complete lane text and the mounted host until the next one is complete; show progress as an overlay | `H/🗣️Interpreter/🖼️surface-views`, `…/🚚️surface-scene-lanes/⚛️receive` | S | Low to medium: scene spine and lane may be of different revisions; keep them as one pair | Browser: no unmount of the canvas across a commit; mount counter; time from commit to changed pixel |
| 2 | Any geometry change transfers all mesh bytes again, one 128 KiB page per guest turn | One content-addressed resource per mesh (or per element chunk): the guest publishes `id -> hash`, the host asks only for unknown hashes, several per turn. Declare it in the scene schema. Guest keeps mesh text per element, rebuilt only for elements the inference delta names | `F/🔨️modules/🖱️ui/🎬️scene`, `F/🔨️modules/🖱️ui/🧬️contract` (window resource), `P/🪟️window`, `H` receive and resources, world window, `S/🖌️render/🧊️world` | L | Medium to high: protocol change across Rust, TS and wgpu host | House: pages fetched after one wall = only new or changed meshes; commit visible under 100 ms |
| 3 | Every BIM command answers `UiDirtyScope::Full`, including pointer moves and camera | Scope per command: pointer move without mutation = the addressed window (none if nothing changed); camera = none or that window; commits = derived from the diff. Skip the refresh when the preview did not change | `E/🖥️play-app`, `E/🧵️gestures` `emit_of`/`settle_taken`, `E/🎮️commands/🎥️set-camera`, `🪟️set-view` | S to M | Medium: a too narrow scope leaves stale panels; needs one law per command class | Count body renders per move (target 1); move under 16 ms |
| 4 | World `SceneKey` ties mesh text to hover, selection, camera and preview | Two caches: mesh lane keyed by revision and visibility options only; instances, camera, selection, preview rebuilt cheaply over it. Section likewise: geometry apart from highlight and overlay | world and section windows, `E/🧵️gestures` slots, `P/🪟️window` (prepare lanes separately) | M | Medium: a missing key input shows stale geometry | `scene_census` plus a mesh-build counter: 0 builds on hover, select, orbit; hover under 16 ms |
| 5 | Plan static layer keyed by hover and selection; hover or selection rebuilds and re-sends the linework | Draw highlight and hover as overlay records over an unchanged base (second lane, so the host does not re-parse the base) | plan and section windows, `F/…/canvas2d-scene`, canvas layers session | M | Medium (scene schema) | Guest time and bytes per hover |
| 6 | Plan mouse move without press or tool is a guest command | Do not send it when the armed utility has no rubber band (declare in the window meta), or end it in the guest with scope `None` | canvas layers session or `E/🎮️commands/↔️canvas-pointer-move` | S | Low; hover highlight, if wanted, must then be done with hit testing in the host | Guest turns per second while moving the mouse: 0 |
| 7 | Commit path computes all 36 inference kinds and walks the whole plan | Want only what mounted windows and panels read; run the rest (clashes, energy, sheets, rules) as a cancellable background job with progress; keep the plan and patch it from the diff | `S/🧬️schema/💡️inferences/🕸️model-graph` (`🧭️plan`, `📡️session`), `F/…/💡️inference` | M (demand) / L (plan patching) | Medium | `UpdateReport.computed_by_kind` plus a timer around `finish_cold` on house and office |
| 8 | Schedule, panels and topology are rebuilt O(n) on every refresh that reaches them | Cache by revision and inputs, as the plan layer does (mostly moot after 3) | schedule window, panels, `E/🕹️interaction` | M | Low | Guest time per body |
| 9 | Prototype component is slow (BIM crates opt-level 1, framework unoptimised) | Measure budgets on an optimised component; raise the profile for hot framework crates only if needed | profile constraints | S | Build time and memory | Same trace, both profiles |

Order: 1 first (small, removes the blank view). Then 3 and 4 (pointer and hover budget). Then 2 (the only way to 100 ms in 3D). 4 must land before anyone enables drawing in 3D.

The value formatting of meshes (`house-memory-1222.md`, change 2, still open) would also cut pages by an estimated 40 to 50 percent.

## How to measure

1. Run the existing latency suite on a quiet machine; add the world and section windows, `Full`-scope rendering as the host does it, and counters (bodies rendered, mesh builds, pages fetched).
2. Browser acceptance: record the hop trace (`recentTurns`) for five scripted events on house and office (hover element, 100 moves, one wall commit, storey isolate, orbit end) and report time to changed pixel.
3. Budgets on the house: pointer feedback under 16 ms, commit visible under 100 ms.

## Not determined by reading

- Real guest time of a pointer move, a commit, the inference run, a slot-hit page turn and each panel body.
- How many panels the default layout requests on a `Full` refresh.
- Instance-lane size for house and office (inline or paged).
- Whether the plan shows any hover highlight from the pointer, and whether the 3D host paints hover before the guest answers.
- Whether drawing in 3D is reachable by a path I did not find (wgpu host, typed entry).
- Whether the history command recorded per hover grows memory enough to matter.
