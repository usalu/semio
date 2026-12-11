# FEM selection click: guest copies and patch intake (2026-12-10)

Task 1 (guest copies): measured and bounded, NOT fixed. Task 2 (main-thread patch intake): fixed in TypeScript, live on reload. No wasm change, no Rust change, no native build left behind (lane `C:\t\sc` deleted).

## 1. Guest: what one selection click copies (task 1, open)

Probe: `matrix-v3/lat-click9.mjs` (worker `postMessage` hook, per turn `retainedReceipt`, the decoded command page, the ui patch ops), `matrix-v3/lat-click8.mjs` (same plus CDP `Profiler` attached to the shard worker). 3D editor, demo document, headless Chromium, dev server, machine under peer load.

Per pick of one node, deterministic (6 runs, 2 consecutive picks in one session, same numbers):

| guest turn | copied items | copied bytes | work units | wall in worker |
| --- | --- | --- | --- | --- |
| first turn after the command page | 11 634 to 11 639 | 2 687 750 to 2 687 809 | 37 412 | 168 to 238 ms |
| second turn | 15 119 to 15 120 | 1 236 687 | 28 253 | 114 to 221 ms |
| next 5 turns, then `startJob` | 133 to 1 822 each | 81 KB to 131 KB | small | 2 to 20 ms |

What the probes rule out:

- The command is one 1 641-byte page (`kind 1`, address `edit.fem.fem3d.fem3d-model.interactionSelect`, args `method pick`, `merge replace`, one target `scope:1:7:element5:fb1_0`, `windowId fem3d-model`): no view state, no snapshot, no document in the ingress.
- Not a cold cache: the second pick of another node costs the same 11 639 items and 2 687 809 B.
- Not hover: the 1.2 s hover before the click produces zero guest turns (host side).
- Not the patches: the three ui patches of a pick are 2, 2 and 20 ops (fem3d-model, fem3d-results, framework.panel.inspection), a few KB, and arrive after the job (task 2).
- Native, same demo document, current tree (`command_cost_profile_3d`, `TRACE=1`, lane `C:\t\sc`, `-j 4`, 787 crates, run green): `select node` (cold) 82 settle turns, 202 items, 141 172 B, ingress 128 345 B; `select other node` (warm) 10 turns, 326 items, 157 124 B, ingress 139 421 B. The browser spends 26 754 items and 3 924 437 B in its first two turns alone: 132 times the items and 28 times the bytes of the native fixture.

Where the gap must be: the fixture dispatches with `dispatch_fixture_action` (calls `app.handle_action` directly with already decoded args and meta), the browser delivers the same action as a command page through `drive_command_ingress` (`reactor/turn/command-ingress-turn`), `OriginalManifestCommandReceiving` (pack parse, action address fields, argument injection, metadata, window view binding, surface refresh) and `plugin_exchange_turn` (`exchange-finish`: effect pull, typed output, ephemeral snapshot, frame encoding). That whole admission path has no native law, so the native `command_cost` table can never see it. The retained-clone ledger counts struct-size quotes of every move on that path (the 51 KB `PendingLatestWinsCommand`, the 16 to 21 KB source and metadata frames), so a path with about 1 450 funded units and about 1.85 KB each reaches 2.7 MB without any document byte moving.

Why it is not fixed here: the served wasm (`semio_hub_fem_component.core.wasm`, 165 MB) has no name section, so the worker CPU profile only shows `wasm-function[N]` (`🗑️generated/lat/p3d-f-w-*.cpuprofile`, deleted) and no Rust function can be attributed; guessing a fix in a framework with this much bounded-step machinery, with three peers editing the same job/session path, would not have been a root-cause fix.

Next step that closes it (in this order):

1. A native fixture for the page route: drive one `AppCommand::Command` page through `reactor_native_command_poll` (as `plugin-runtime-plugin-builder-contract-part-6/📥️command-ingress-pages` does for its test app) against the FEM 3D editor app, and print the same per-turn ledger (`take_maintenance_unit_costs`, `take_preparation_phase_costs`) as `command_cost`. That is the missing native law: `a_select_command_page_copies_a_bounded_number_of_bytes_independent_of_the_catalog` with ceilings of about 15 percent over the first measurement, and the browser numbers above as the failing reference.
2. Build the wasm once with the name section (profile `browser-small` plus `-C strip=none` or `wasm-opt --debuginfo`) and run `lat-click8.mjs`: it already writes the worker profile of the pick.

## 2. Main thread: patch intake (task 2, fixed)

Probe: `matrix-v3/lat-intake2.mjs` wraps `OwnedUiPatchIntake.advance` and `OwnedUiSceneBindingCursor.advance` of the running page (dynamic import of the served module, no source change) and reports per patch the steps, the advance wall time, the span (including awaits) and the phase census; `matrix-v3/prof-tree.mjs`, `prof-incl.mjs` read the main-page CPU profile.

### Root cause

The retained ui pipeline meters work in cost units and moves of one microstep each, and every cursor `advance(grant)` ran exactly ONE move although the intake grant is `{maxItems: 256, maxBytes: 65536}` (its own comment says "256 items per step keeps each slice sub-millisecond"). Every move crossed the whole advance chain (intake, instance, wire, surface, binding, cursor, two step-record allocations) and one macrotask yield was owed every 1 024 steps, so a patch of a few hundred bytes cost tens of thousands of steps. The scene packet of the 3D model and results surfaces is re-prepared on every selection (two `set-component` ops each, about 2 KiB of component bytes): 48 902 and 39 669 binding steps, 45 777 and 37 197 of them in the packet parse (one varint byte or one persistent-index edit per step). Per patch phase census before (steps, ms): fem3d-model `scenes` 49 235 steps 45.6 ms; fem3d-results `scenes` 40 085 steps 41.2 ms; inspection `input` 19 385 / 17.9 ms, `symbol-edit` 33 955 / 17.5 ms, `validation` 11 804 / 9.1 ms, `scenes` 8 534 / 6.1 ms.

### Fix (TS)

1. `🧵️retained/🔁️batch/🟦️.ts` (new): `advanceProgramBatch(program, grant, fault?)` and `retainedBatchLimit(grant)`. One advance runs as many moves as `grant.maxItems` allows, stopping at `min(8 192, grant.maxBytes - 2 304)` cost units (so the summed cost never exceeds the grant when a move costs at most the 2 304 reserve, the largest move there is: a 512-byte text decode, 2 112). Moves keep their exact order and cost. A grant of one item keeps the exact one-move step, so every cancellation-prefix law (which drives the cursors with one-item grants) is unchanged; the host intake grant of 256 items batches.
2. Applied to the cursors that carry the cost: `🎬️scene/🟦️.ts` (`OwnedUiSceneCursor`, packet parse), `🎬️scene/🧾️typed/🟦️.ts` (projection), `🛡️validation`, `🩹️operations` (all through `advanceProgramBatch`), `📦️wire/🟦️.ts` (decoder state machine: same loop, stops on a zero-cost move), `🖼️surface/🟦️.ts` (`OwnedUiSurfacePatch.advance`: also stops when the owner has maintenance pending, so maintenance keeps its turn between patch moves, and at every phase boundary, holding the move that crossed it for the next call, so the returned phase and cost stay exactly attributable: `scenes`, `validation`, `hash`, `staging`, `notifications`).
3. `🎬️scene/🔗️binding/🟦️.ts`: the nested parser and projection drives used a constant one-item grant; they now use the grant of the advance that is running, so the host grant reaches the scene parse.
4. `🔌️PluginRuntime/🔁️turn-settle/🟦️.ts`: `createUiIntakeSliceV1()` (new): the yield predicate of one drive is the stride of `uiIntakeOwesYieldV1` or 8 ms of wall time since the drive started or last yielded (restarts at the first step after a yield, so time other tasks took is never charged to the drive). A step used to be about a microsecond, so a stride of 1 024 steps was a bounded slice; a batched step is not, so the stride alone would hold the thread for up to 100 ms. `🧺️handle-ui-intake/🟦️.ts` uses it at the four intake drive loops (patch intake, publication close, intake close, maintenance); the pure predicate (and its law in `ingress-generation-gate`) is untouched; the two retirement-ladder loops keep the pure predicate.

### Before and after (3D, one pick, `lat-intake2.mjs`, same page, dev server, peer and vitest load on the machine)

| patch | steps before | steps after | advance ms before | advance ms after | span ms before | span ms after |
| --- | --- | --- | --- | --- | --- | --- |
| fem3d-model (2 ops) | 54 313 | 632 to 637 | 50.0 and 82.2 | 12.0 and 11.4 | 148 and 201 | 26.7 and 26.1 |
| fem3d-results (2 ops) | 44 855 | 577 to 582 | 45.6 and 68.6 | 9.9 and 9.4 | 72 and 92 | 13.8 and 13.9 |
| framework.panel.inspection (17 upserts, 1 set-children, 2 removes) | 89 104 | 5 037 to 5 041 | 67.3 and 71.0 | 20.8 and 20.5 | 138 and 156 | 86 and 63 |
| sum | 188 272 | 6 246 to 6 260 | 163 and 222 | 43 and 41 | 358 and 449 | 126 and 103 |

Steps down by 96.7 percent, intake wall time down by 74 to 81 percent, span (intake including its awaits) down by 65 to 77 percent. 2D (5 patches of the 2D editor, after only): 293, 283, 294, 283 and 2 407 steps, 6.0, 4.3, 5.0, 3.7 and 14.3 ms.

Main page CPU profile (CDP 200 us, whole 7 s capture): `installOwnedUiPatchTurn` 147 ms inclusive before, 57 ms after; JS outside idle and native 1 109 ms before, 734 ms after. Selection shown in the inspection tree, in page, 1 087 to 1 494 ms before (4 runs), 1 008 to 1 304 ms after (2 runs, one with the vitest suite running): a gain of the intake share only, the 300 ms budget is not met, see section 4.

### Laws and tests

- `🧵️retained/🔁️batch/batch.test.ts` + `cases.json` (language-agnostic cases; oracle: `Iterator.from(generator).toArray()` of the unbatched program): bun, 9 pass. Cases: one-item grant is the exact one-move step, host grant runs a short program in one call, soft byte cap, minimal grant keeps the reserve, item budget, empty program; every grant sees the exact unbatched move sequence of a 997-move program; overspend refused like the unbatched advance; limit formula.
- `🧺️handle-ui-intake/slice.test.ts`: bun, 2 pass (stride law equal to the pure predicate for 0 to 4 096 with a standing clock; wall slice and rebase after a yield with an injected clock). The four bun files of that folder: 16 pass.
- UiDocumentStore typed-wire suite (`📃️UiDocumentStore/🧪️tests/🧪️suite`, vitest 4, jsdom, ad-hoc config `sc-vitest.config.mjs`): 216 tests, 211 pass in the full run, plus the timeout test alone (`OwnedSceneJsonDocument`, 345 s under load, over the 240 s default of that config) passes, so 212 pass; the 4 failures are the three `Owned*Inventory` laws and `OwnedWire links` which read source files by a path the ad-hoc config resolves without the `🧰️framework` prefix (`ENOENT C:\🔨️modules\...`), untouched code. A first, unconditional batching (not gated by `maxItems`) broke 3 laws that count one-move prefixes (`expected 58 to be greater than 100`, `expected +0 to be 11000`, `expected 14 to be greater than 100`): that is why the batch is gated by the grant instead of rewriting those laws.
- Two numeric thresholds of the Nakagin-scale laws in `🧾️owned-intake-and-surface` follow the new granularity (the properties are unchanged): `longestSamePhaseRun` must exceed one yield stride (1 024, was 4 096: "a phase-name-only progress guard of one yield stride would reject this patch"), the whole-graph walk and the delta are measured in cost units instead of steps (`validation` > 10 maximum-cost moves per node: measured 10 273 248 against 773 120; delta < 8 per replaced record: measured 5 040 against 24 576), the packed lane-set delta law is `second.steps * 3 < first.steps` (measured 1 826 steps against 6 983, was 18 565 against 105 416 with factor 4).
- Browser: `matrix-v3/run.mjs 3d --only selection,inspection,tree,history,utilities` (50 rows, the run had not finished when this report was written): 25 PASS, 20 SLOW (budget 300 ms, as before), 5 FAIL: `3d.ckp.commit`, `ckp.create-alternative`, `ckp.switch-alternative`, `ckp.checkout` (already FAIL in the coordinator's `h1210f` run at 13:08, before any change of mine) and `3d.util.hover-highlight` (PASS at 82 and 114 ms in `h1210e`/`h1210f`, FAIL now). The hover failure is reproduced with batching disabled (limit forced to one move, run `mx3d-h2`), hover produces no guest turn and no ui patch (section 1), and `World3dHost/🔭️scene-schema` and `🧭️fit-and-presence/🔸️meshes-ref` carry uncommitted edits of the earlier camera-dispatch change: not caused by this change, but not cleared either.

## 3. Changed files

TS source (relative to `C:/semio/🧰️framework`):
- `🔨️modules/🖱️ui/🧬️contract/🧵️retained/🔁️batch/🟦️.ts` (new), `🔁️batch/cases.json` (new), `🔁️batch/batch.test.ts` (new)
- `🔨️modules/🖱️ui/🧬️contract/🧵️retained/🎬️scene/🟦️.ts`, `🎬️scene/🧾️typed/🟦️.ts`, `🎬️scene/🔗️binding/🟦️.ts`, `📦️wire/🟦️.ts`, `🖼️surface/🟦️.ts`, `🛡️validation/🟦️.ts`, `🩹️operations/🟦️.ts`
- `🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔁️turn-settle/🟦️.ts`, `🧺️handle-ui-intake/🟦️.ts`, `🧺️handle-ui-intake/slice.test.ts` (new)
- `🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🧪️tests/🧾️owned-intake-and-surface/🟦️.tsx` (three thresholds, see above)

Ticket inputs kept (`$T22`): `fem-click-copies-and-intake-2026-12-10.md`, `sc-test.sh` (native run, lane `C:\t\sc`, deleted), `sc-vitest.config.mjs`, `matrix-v3/lat-click8.mjs` (worker profile of a pick), `lat-click9.mjs` (patch ops and sizes), `lat-intake2.mjs` (intake step census), `prof-tree.mjs`, `prof-incl.mjs`. Generated output in `🗑️generated/sc` and `🗑️generated/lat` (logs, cpuprofiles) is to be deleted with the ticket.

## 4. What is left on the main thread (about 740 ms of JS per click, profiled, dev build)

- React render and commit about 330 ms in the React development build (`exports.jsx` 131 ms alone is the dev `createTask` stack capture; `TreeItem` 47 ms, `readTreeValueControls` 20 to 23 ms of forced layout per tree row mount, `World3dHost` 14 ms). A production build would remove most of it; the matrix runs against dev servers.
- `shared-border commit` 94 ms: the other agent's topic.
- Intake 41 to 43 ms, of which 20 ms is the floor of re-preparing two 3D scene packets that the guest republishes on every selection (two `set-component` ops each). Whether the guest needs to republish the model and results scenes for a pure selection change is a guest question tied to task 1 (a selection should travel as interaction state, not as a new scene packet); if the packets are byte-identical the TS side could skip the parse by content hash (untested: the component payload is paged out of band, a hash probe needs a payload reader).
- Order and overlap: the patches of one pick are installed one after the other and each acknowledgement turn waits for its install; overlapping guest turn and install changes the ack ordering contract and was not attempted (see `fem-host-turn-overhead-2026-12-10.md` section 4).

NOT READY: task 1 (guest first-turn copies of a selection page, 2.7 MB and 1.2 MB) is measured but not fixed (needs a native page-route fixture and a name-section wasm); task 2 patch intake is READY (TS live), not enough alone for the 300 ms budget.
