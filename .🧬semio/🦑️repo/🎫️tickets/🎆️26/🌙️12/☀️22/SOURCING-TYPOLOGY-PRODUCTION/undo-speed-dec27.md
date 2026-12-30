# ↩️ Undo and redo of a stock deletion: 7 to 10 s (F2), 27 December

No Rust was compiled, no test run, no browser used. The cause is found by reading and fits every timing in
`fixes-check-dec26.md`; it is **not measured**.

FW = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, APP = the curation subset folder, INGRESS = `FW/🧵️instance/🪆️children/📥️staging/🚪️ingress/🦀️.rs`.

## Trace of one undo

| Leg | Where | Estimate from the code |
|---|---|---|
| Shell command turn | `PluginRuntime/🚚️handle-turn-drive` `runQueuedTurn` (holds the lane, banner after 5 s) | waits for the whole chain below |
| Reserved job `undo` | `FW/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes` `SpawnJob`, one trivial step, then commit units | a few turns |
| History | `commit_framework_history_route` -> store `undo_lane_position` -> `adopt_tail_step` | tail snapshot or a short fold; not proportional to the history |
| Inverse | `delete-object` -> one `create-object` with the curated slot | O(stock) once: diff and `catalog_handle_of_types` hash the kit type list |
| Derived member | `follow_derivable_children` (INGRESS) | **the wait, below** |
| Render | `UiDirtyScope::Full` | starts after the command settles; delete shows 29 rows in 0.45 s, so the render itself is not the 7 s |

## Cause

1. Every create and delete gives the document's composed `catalog` child a new **content-addressed** id
   (`🧬️mutations/💥delete-object/🔺️diff`, `🧱create-object/🔺️diff`, `catalog_handle_of_types`).
2. The follow pass retires the old child store (closed one item per maintenance turn) and opens the new one.
3. Undo and redo go back to an **earlier id**, whose store is normally still in `child_member_retirements`. INGRESS then
   refused to open it (`member_is_retiring` -> `deferred`), set `child_follow_awaits_retirement`, and waited.
4. While that flag stands, `advance_typed_operation_publication` (`FW/🧵️instance/🔌️plugin-app-impl/🦀️.rs:396`) only
   re-runs the follow and returns **before** `step_framework_reserved_commit`. So the undo result, and the refresh after
   it, wait for a whole child store to close, one retirement unit per host turn.

Delete never waits (its id is new): 0.45 s. Undo returns to the pre-delete id: 7 to 10 s. Redo returns to the id the
undo retired: 7 s. Restock undo returns to the pre-restock id: 5 s.

## Change (framework, domain-neutral)

- `FW/🪆️child/🔭️closure-source-and-content-owners/🦀️.rs`: `member_is_retiring` replaced by `member_is_lending` and
  `take_lending_member`; lease disposal picks the lending retirement when two share an artifact id.
- `FW/🪆️child/🦀️.rs`: export.
- INGRESS: the follow never waits for a retiring child. If that child still lends a snapshot read, its store is
  untouched (`ChildMemberRetirement::close_step` returns early until the leases are back), so `revive_child` moves the
  same store back. Otherwise no lease can look it up any more, and a new store is opened beside the closing one.
  The only remaining deferrals are a full retirement registry and more stray members than one pass admits.

## Test

- `APP/✏️editor/🧪️tests/🧬️app/🦀️.rs`
  `stock_deletion_history_holds_its_catalog_member_without_waiting_for_a_retiring_store`, case
  `APP/🧪️tests/🧫️fixtures/history-catalog-member.json`: delete, then undo, redo, undo; after each commit the member of
  the reached step is live. Expected to fail before the change. No third-party cross-check applies (store ownership).
  The revive branch is only taken if the catalogue content view holds a snapshot lease; the test does not tell which branch ran.

## Other undo steps

Count change, value change, image, caption, camera, placement and representation steps leave `catalog` unchanged (their
diffs set no handle), so they never replaced the member and do not have this wait. Restock and `create-object` do.
They all still use the reserved job path; its own cost is unmeasured.

## Unverified, and the numbers that decide

1. Compile: `semio-plugin` child and instance crates, then `semio-s-artifact-sourcing-curation-editor-tests`, the new
   test plus `curation_undo`; also the `semio-plugin` child registry and builder contract tests.
2. After a component rebuild, run `probe-undo-dec26.ts`: `undo ms`, `redo ms`, `undo2 ms`, `undo restock ms`.
   - Under about 1 s: cause confirmed.
   - Still above 3 s: the wait is not (only) this. Then read `stage` of the stalled command and count guest turns for
     undo against delete (`settle_framework_reserved_admission_counted` returns the turns): hundreds of turns mean
     pacing or a ladder wait; few turns that are slow mean per-turn compute, which needs a browser profile.
3. Not changed: the content-addressed child is still replaced on every create and delete, so each step still closes one
   kit store in the background. A stable child id updated by child mutations would remove that work; it is a schema
   change across every curation fixture and was not done.
4. If the shell holds the command until maintenance is idle (not only until the guest has no typed work), the
   banner could still show for delete and undo alike; delete showed none, so this is not expected.

## Port to the build tree S26 (27 December, later)

All of the above now lives in `/Users/ueli/t/s26`; the edits made earlier in the shared tree are not the build source.
S26's follow pass has no member events and no `astray` list, so the port is smaller: the follow no longer has a
deferral from retiring children at all. The test and `history-catalog-member.json` are ported. `rustfmt` parses the files.

## Curate click over 200 ms

Read, not measured.

- **Fixed:** every curation command emitted `UiDirtyScope::Full` (the `Emit` default), so one click repainted all
  windows, panels, utilities, tools, engagements, measures and labels. `sourcing_curation_finish_emit` now answers a
  partial scope (pool, curated, preview, details, grid, artifact panel) for an emit that only adds, counts or removes
  curated entries. Law `a_curation_click_repaints_only_what_reads_the_curated_list`, case `curated-list-scope.json`.
  The size of the gain is unknown.
- **Fixed by `explore`** (already in S26): a committed click reported stale and sent again.
- **Not fixed:** pool and curated each re-send their whole `rows` lane, pictures included, because the curated count is
  a cell of the row (about 1.2 KB of path data per row; about 600 KB per table at 280 stock kinds). Pictures in their
  own lane would need a table scene and renderer change.

## First edits after start: 0.5 to 5.5 s

Not proven. What the source says can sit in front of an early click:

1. The build under test opens the example twice and drives about 140 one-round-trip turns (`boot-dec27.md`); the
   current source already does not on a static site.
2. The geometry job. Since the `boot` change the table renders queue about 74 resolutions for it. Its contract
   checkpoints every step, and every checkpoint repaints the five windows of `operation_progress_scope`; an early edit
   shares the actor with those steps (15 to 30 ms each, cold) and repaints.
3. First-call compile of the command and render code in the browser.

No change for 2: a longer step blocks a turn longer, and a geometry contract of its own would split the factory shared
with Restock. Measure first.

## Numbers that decide (after the build)

`LABEL=x bun turn-log-boot-dec27.ts`, then one click on `+` in the first 3 s and one after 30 s, both with the turn log:

- Turns between the click and the patched pool row, and their guest ms.
- Early click only: count of geometry-job turns and `surface-visible` repaints in that span. If they are most of the
  time, give evaluate-geometry its own resumable contract with `checkpoint_every_steps` 8.
- Late click: guest ms of `surface-visible sourcing-pool` and `sourcing-curated`. If over about 100 ms together, the
  rows lane is the cost and pictures need their own lane.

## Measured on 6393 (S26 build), 28 December

Probe `🗑️generated/undo-speed/turn-log.ts` (restock, undo, four curate clicks), one Chromium under
`repo capacity run --memory=1500` (the warden cancels an ungranted browser). Deletion undo and redo take 0.2 s
(coordinator): the child cause is confirmed.

### Undo of a restock: the geometry job keeps running over objects that are gone

| | |
|---|---|
| Restock shown | 1.6 s after the click (59 turns) |
| Geometry job `evaluateGeometry` (operation 704) | starts with the restock, about 13 s in total for the new objects |
| Guest during the 8 s after the restock | busy the whole time (about 1,500 turns, 1 s of guest work per second) |
| Undo | patches for the restored rows at +0.27 s; 1,067 turns, 4.5 s of guest time; "30 of 30" at +4.9 s, with the job's last progress frame at +4.8 s |
| Progress control at +0.27 s | "Build Geometry … cancel" of operation 704 |

The 9.4 s of the coordinator (undo 3 s after the restock) and the 4.9 s here (undo 8 s after) are the same end of the
same job. Not quadratic: not the 250 inverse mutations, the catalogue id, the snapshot or the render. The geometry
cache held the requests of the removed objects (keyed by instance and object id, dropped only when the same id asked
for something else), so the job evaluated all of them after the undo.

**Fix (S26):** `geometry_cache::retain_stock(revision, ids)` drops the holds of objects no longer in the stock; the
editor calls it from `render_body` and `pending_effects` with the catalogue child id, which changes exactly when the
stock does. Law `objects_that_left_the_stock_are_not_evaluated`, case `🗃️geometry-cache/🧪️tests/🔬️unit/🔣️left-stock.json`.
Not compiled.

**Still open (shell, TypeScript):** the rows were patched at +0.27 s but the screen showed them only when the guest went
idle. A job-completion settle (`deliverJobCompletionTurn` in `🚚️handle-turn-drive`) publishes after
`settlePluginTurn` returns, so any running background job can hold back a finished undo. Not changed.

### First edits after start, curate clicks

Click to patched pool row, by the turn log:

| Click | Time | Guest turns | Guest ms |
|---|---|---|---|
| 1st, 0.6 s after the first row | 0.66 s | 116 | 672 |
| 2nd | 0.22 s | 110 | 279 |
| 3rd, 15 s later | 0.18 s | 111 | 240 |
| 4th | 0.28 s | 109 | 687 (two late turns after the patch) |

- The first click pays about 0.4 s of one-time cost (its first `surface-visible` turn alone 218 ms): browser compile of
  command and render code on first call. The start-up geometry job was busy for about 1.1 s after the first row and
  shares that window. Both are gone after 2 s. The 5.5 s of `explore` was on the old build, which opened the example
  twice; it did not reproduce.
- A warm click is about 110 turns: about 0.15 s of publication steps before the first render. That is the framework's
  retained publication ladder; over 200 ms happens when the machine is loaded. Not changed.
- The row-text check of the probe never saw a click (the count sits in an input), so its `early*`/`late*` times are
  meaningless; the table above comes from the patch timestamps.
