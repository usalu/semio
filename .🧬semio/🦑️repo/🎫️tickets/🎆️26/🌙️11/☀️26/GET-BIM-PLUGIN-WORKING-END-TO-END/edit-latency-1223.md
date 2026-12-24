# ⏱️ Edit and key latency in the guest

Traced by reading the source on 2026-12-23 (live tree; served snapshot `66865e6e7f55` not diffed against it). Nothing was compiled or profiled here. Measured numbers are from `browser-findings-1223.md`: tool key 260 ms (guest command 80 ms), "Add Material" 766 ms of guest time in 156 turns after a 250 ms `hostEvent`, shell renders the tree 4-6 times per edit.

**Correction (later the same day):** `edit-turns-1223.md` replaces causes 1 and 2 below with measurements.

E = the BIM editor folder.

## The three paths

Cost: C constant, E with the edit, M with the model, W with the number of mounted windows and visible panels.

### Tool key (`armWall`)

| step | cost | basis |
|---|---|---|
| command ingress, retained job admission, one `BimCommandWork` step, publication and receipts | C, several turns | the BIM step is one call; turn count not traced |
| emit `SetActiveUtility`; shell applies it and asks for a refresh (second guest call) | C | read |
| refresh: one surface event per body; was all 7 window bodies, utilities, tools, engagements, measures | W | read, narrowed below |
| plan body: **rebuilt the whole static layer** (filter linework, JSON-encode every record) because the layer key held the utility | M | read, fixed |
| world body: the cheap scene lanes are rebuilt when switching between select and a drawing tool (`armed` is in the scene key; meshes are reused within a revision); section and sheet rebuild per render | M | read, open |
| inference: revision unchanged, so no compare and no walk | C | read |

### "Add Material"

| step | cost | basis |
|---|---|---|
| `hostEvent` of the click (250 ms measured) | unknown | not traced |
| command job, `record_mutations` (one mutation: no snapshot clone), commit, publish | E + C turns | read |
| scope `Full`: every mounted window and visible panel, utilities, tools, engagements, measures, labels | W | read |
| first body to ask: `previous == snapshot` deep compare, then a walk of the plan nodes (a material is a graph read, so not gated) | M | read; small on an empty model |
| plan body: new revision, so the static layer is rebuilt although nothing drawn changed | M | read, open |
| `pending_effects` dispatches `analyseModel` when checks are open: a second job in slices of 32 nodes with progress | M / 32 turns | read |
| its completion returned `Emit::default()`, scope `Full`: **a second refresh of everything** | W + M | read, fixed |

### Undo

Framework history command, scope `Full` (W). The session cannot explain the change, so the deep compare fails and it walks the whole plan and clones the snapshot into the session (M), then plan layer rebuild (M) and the same background analysis (now with a narrow refresh).

## Fixed in the BIM source (live)

1. The finished analysis now refreshes only `refresh_scope::checked()`: schedule window, panels properties, families, diagnostics, clashes, rules, and the status line. Before: everything, after every edit.
2. The plan layer no longer depends on the armed utility; `compose` puts the utility record in front of the cached items. A tool key now costs a copy of the items instead of a rebuild. Output is byte for byte the same.
3. `SetActiveUtility` refreshes plan, world, section and sheet, not schedule and family.

Files: `E/🖥️play-app/🦀️.rs`, `E/🖥️play-app/🔄️refresh-scope/🦀️.rs`, `E/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs`, `E/🎮️commands/🔎️analyse-model/🦀️.rs` (about 1.3 KB added).

Tests that count work, **written, not run**: `E/🧪️tests/🎯️refresh-scope` (exact bodies for `armWall` and `analyseModel`, expectations in the fixture's `redrawn`), `E/🧪️tests/🔬️unit` (arming a tool leaves the layer census at one build). `rustfmt --check` parses the files; the fixture loads.

## Framework causes, ranked by expected gain

| # | cause | place | proposed fix | certainty |
|---|---|---|---|---|
| 1 | **Withdrawn.** Other surfaces are deferred only while a render returned no tree; surface reconciles run side by side | see `edit-turns-1223.md` | none | refuted in the source |
| 2 | **Wrong assumption, do not build on it.** The 156 turns are not about 5 ms each: the median turn is 0.4 ms, and 3 polls of 70-145 ms per command hold over 80% of the time. The cost is moving the command and its view state into the guest | see `edit-turns-1223.md` | cheaper command decode and view clone, fewer command bytes, fewer commands | measured from the browser trace |
| 3 | A tool key is a guest command plus a refresh, though the utility is view state | command route for `SetActiveUtility` | the shell arms utilities bound to keys itself and only refreshes | two calls read; the saving (about 80 ms of 260) is from the measured span |
| 4 | Background analysis goes through the shell as a dispatched command with its own job, progress frames every 16 ms slice and completion | `pending_effects`, `turn-settle` | a background job the guest drives itself, progress only on change | read; gain for the first visible result assumed small |
| 5 | Every requested surface is rendered and then diffed, even when its inputs did not change | refresh surface events | a per-surface input key (revision, view state) checked before render | read |
| 6 | The shell renders the whole tree 4-6 times per edit, 18-24 ms each, React development build | shell | batch patch application per refresh | measured by bim-browser |

`plugin_refresh_ui` (JSON encode and hash of every section) is not on the React path, which uses surface events.

## Open in BIM

- Plan, section and sheet rebuild all records on every new revision, also for edits that draw nothing (materials, types without elements). A key from the drawing's own inputs would skip that (M).
- World scene lanes (not the meshes) rebuild when switching between select and draw.
- `operation_progress_scope` refreshes the schedule window and the outliner on progress; whether the analysis triggers it on every slice was not verified.

## Not proven

Where the guest time goes by function, the turn breakdown, and how much the three fixes save. They remove work by construction; only a profile gives milliseconds. 100 ms per edit and 50 ms per key are not reachable from BIM changes alone: items 1 to 3 are needed.

## Second round (BIM source, live; nothing compiled or run)

1. Plan, section, sheet: a new revision that draws the same keeps what was encoded. The plan compares the filtered linework with the kept layer's; section and sheet key by the revision since which their drawing is unchanged (`gestures::drawn_since`, `gestures::kept`). Section with a selection still keys by the real revision (its highlight reads rooms and holes outside the linework). Per-element partial rebuild is not done: layers are ordered by paint layer, not by element.
2. World on arming a tool: not fixed. `PreparedScenePages` has private lanes, so only the selection lane cannot be replaced from BIM. Proposal for the plugin owner: `PreparedScenePages::with_lane(key, text)`, then `armed` leaves `SceneKey`. My earlier statement that meshes rebuild was wrong.
3. `operation_progress_scope` override removed (framework default `None`): it refreshed schedule and outliner once per cancelled or progress-reporting operation, not per slice; no BIM body shows progress.
4. Undo, peer edit, load: the session walks the rows that differ (`touched_between` in the diff crate, joined with unapplied recorded diffs) instead of the whole plan. The compare itself is still linear in rows.
5. Creating materials, types or families alone now asks for schedule, family windows and the panels (not plan, world, section, sheet); a library selection redraws only the family windows and panels. Other edits keep `Full`: a property or rename can show in tags.

Large model, still linear per edit: the snapshot compare and `touched_between`, the `previous` clone on a cold finish, `chrome::facts` and the interaction topology (not measured).

Tests added, not run: incremental `a_change_nobody_recorded_is_walked_by_the_rows_it_differs_in`; unit `a_window_reads_its_drawing_once_per_revision_and_keys_an_unchanged_one_like_the_first`, census changes in the plan and section tests; refresh-scope fixture row for `createEntity` material and `a_library_selection_leaves_the_drawings_and_progress_refreshes_nothing`.
Checked: rustfmt on the edited files, fixture JSON parses, crate sizes under 262,144 (bim 253,531; inferences 249,688; gestures 168,128; diff 87,236).

## New library row only in the second refresh

Cause: the shell asked each tree window for exactly the old row count (`treeWindowRequestAtRows` clamps `rows` to `total`), the guest serves exactly that, so the appended row needed a new measure and a second request, which queued behind `analyseModel`. Not caused by the narrowed scope: that window request is its own partial refresh of the panel.

Fix (live TypeScript, also in `~/.frz/planb/src`; the four existing files there were read-only and are again): `treeWindowGrowthRequestsV1` in `Interpreter/🪟️tree-windows/🟦️.ts`, fixture `ui/🧬️contract/🧪️tests/🧫️fixtures/🪟️tree-window-growth.json`, test in `🧠️short-answer-window`. `repo test-file` on `Interpreter/🟦️.tsx`: 261 passed. Not checked in a browser. The wgpu host's Rust mirror of the window rule is unchanged.

Longer or sorted lists (by reading): a wholly shown list includes the row wherever it sorts. In a list longer than its window the row comes with the first refresh only if it sorts inside the window; appended at the visible end (offset > 0) it still needs the re-measure, and outside the view it appears on scrolling. A full body node ledger leaves no spare rows.

## commit-compute: per-edit cost that grows with the model, and reveal after create (for 1223d)

### Model-size cost
The snapshot is not structurally shared: `RetainedOrderedMap` is `Vec<Vec<(K,V)>>`, so clone and `==` are deep and pointer equality is not available without `Arc` pages in the framework.

Done:
- `element_topology` groups rows by parent and host once; before, it scanned every kind per storey and four collections per element (model x storeys, model x elements). Test counts one read per added wall and opening.
- Outliner: same grouping once per render; before, each storey row scanned every kind and each element row four collections.
- Status count: `storey_of_row` instead of searching the kind table per id.

Not met: an edit is still linear in the model (snapshot compare, `touched_between`, snapshot clone, full topology for selection revalidation, the status count). The 50,000-element target needs paged `Arc` maps in the framework and an incremental topology; neither is done, and no timing was measured.

### Reveal after create
- Create already selects the new item. The tree now scrolls a new selection into view once; the schedule marks selected element rows (`selectionJson`, it sent none) and scrolls to them.
- Library domain is now `Topology` (was `Flat`), so undo prunes a selection of a removed type or material.
- Open: a row outside the window the shell asked for is not materialised, so it cannot be scrolled to. Needs `TreeWindow.revealed: Option<u32>` (index of the selected row) in the contract, codec and wgpu shell, filled by the panel builder from the selection.

### Checks
Interpreter suite 265/265 (four reveal cases, fixture `tree-reveal`). The schedule table's scrolling has no test and nothing was checked in a browser. Rust not compiled; the new Rust tests have not run.

## commit-compute: measurement and `TreeWindow.revealed`

### Measurement (not yet run)
`✏️editor/🧪️tests/⏱️edit-cost/🦀️.rs`, registered in the `semio-s-artifact-bim-model-v1` package:
`repo cargo test --release -p semio-s-artifact-bim-model-v1 --lib edit_cost -- --ignored --nocapture`
Rows: 1,000 / 10,000 / 50,000 elements times move wall, set property, create material. Columns: clone, compare, equal, touched_between, topology, status, plan demand, all kinds (to 10,000).

### `tree-window-revealed-1223.patch` (not applied, not compiled)
- `TreeWindow.revealed: Option<u32>` in contract, field list, kernel JSON, wgpu mirror, generated TS, typed wire codec and schema text.
- Guest: `TreeWindows::revealing(selected)`, `is_selected`, `reveal(node_key, index)`; BIM outliner and library declare it.
- Both shells scroll once per new index (`reveal_scroll` in wgpu, `treeWindowRevealScrollV1` in React).
- Test struct literals of `TreeWindow` gain `revealed: None`, including those in the GIS, FEM, Forms and Layout plugin tests.
- `git apply --check` passes on live. On base 66865e6e7f55, 36 of 43 files apply; the other 7 need their live version first (outliner, tree-reveal fixture, UI projection schema, and four Interpreter files).
- The React scroll rule was run alone against the fixture (4/4). Nothing else in the patch has run.
- Not covered: the families and classification panels, and a row inside a collapsed container or below an unbuilt site.

## commit-compute: reveal, second pass (1223e)

Two patches with the same change: `tree-window-revealed-1223.patch` (live and base) and `tree-window-revealed-1223-bim.patch` (`~/.frz/bim` as it stands, with TypeScript, both fixtures and the earlier reveal work). The variant leaves other people's unfrozen changes out.

- Doors, windows, wall sweeps, curtain panels, grids, views, sheet parts, storeys, buildings and sites: the outliner derives the rows holding each selected one (`way_to`), opens those containers and names the child. A row the user closed stays closed, is highlighted and is the scroll target.
- A row not built yet is placed from the nearest materialised row above it and followed further down until measured. The reader's own input drops the pending correction. The deepest list answers, and a list that left the viewport keeps its answer (both were faults of the first patch).
- Families and classification panels name the picked family and the first assigned entry.
- Two faults found by running the suite on a clone of the build state: a missing comma in an import, and `treeWindowRowExtentPx` not exported by `@semio-tech/ui-react`.
- Build state, not this patch: `World3dHost/🎯️marquee-and-bridges/🟦️.tsx` declares `world3dMarqueePathActive` twice (lines 281 and 371), which fails one Interpreter test.
- `picked-item-shown` has a door case.

### commit-compute: reveal, third pass (both patch variants regenerated)
- `TreeWindow.revealedRow` carries a hash of the row's id; both shells answer a reveal per row identity, so a selected row that only changes position (a collaborator adds one before it) is not scrolled to again. Two fixture cases.
- Web: `watchTreeReaderInputV1` counts input inside the tree or on any element around it (an outer scrollbar), for the pending reveal in the tree, the table and the window observer. One test.
- A row opened for the selection already stays open: both shells record every measured container as open, so nothing was changed there.
- Interpreter suite on a clone of the build state with the variant applied: 277 of 277. The duplicate declaration in `World3dHost` noted above is gone from the build state.
