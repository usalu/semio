# 🧱️ Proposed decisions for 19 code blockers, 31 December 2026

Source list: `🗑️generated/blockers-b.txt`. Checked on the hub against the live tree from 04:30. Nothing was triaged, resolved, compiled, built or tested. The only repo command run was the read-only `repo limits` on three manifests.

"Measured" means a command gave the number today. "Read" means seen in source. "Inferred" is my conclusion.

## Overview

| Id | Proposed decision | Priority |
|---|---|---|
| g1-m15-693 | accepted | p1 |
| g1-m15-687 | accepted | p1 |
| g1-m15-686 | accepted | p1 |
| g1-m10-1102 | resolved | |
| g1-m18-1335 | accepted | p2 |
| g1-m15-671 | accepted (half landed) | p2 |
| g1-m15-669 | resolved | |
| g1-m18-1333 | accepted | p2 |
| g1-m21-785 | resolved | |
| g1-server-3886 | accepted | p2 |
| g1-server-3884 | resolved | |
| g1-server-3882 | resolved | |
| g1-m15-692 | accepted | p2 |
| g1-m03-627 | accepted | p2 |
| g1-m21-772 | accepted | p2 |
| g1-m21-757 | accepted | p2 |
| g1-m18-1319 | resolved | |
| g1-server-3888 | accepted | p3 |
| g1-m18-1318 | deferred | p3 |

## Source boundaries

The repository limit is 262144 bytes, 4000 active lines and 32 files per crate (`…/📚️library/⚡️caching/🔣️policy.json`, `storage.sourceBoundary`). None of the three crates has its own `rust-source-boundary` entry that changes this. Read: the early Cargo check is report only (`…/🏗️build/🚧️limits/🚧️boundary/🔣️.json`, `"enforcement": "report"`). Not checked: whether the compiler admission path still refuses these crates today. Raising the limit is not proposed.

### g1-m15-687: accepted, p1 (energy simulation session)

- Crate `semio-s-artifact-energy-model-session`, manifest `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/📦️packages/🦀️rust/Cargo.toml`.
- Measured: library test unit 325451 bytes and 4760 active lines, 32 files. Over on bytes and lines, and at the file limit.
- Owner: ticket `26/09/06/ENERGY-PLUGIN-END-TO-END`.
- Mend: split along module borders. `🎛️variation` with `🚦️run-queue` is a clean border (they use only `crate::model` and `crate::variation`): 37496 bytes and about 856 lines with their tests. That alone leaves about 287955 bytes, so also move the root unit tests `🧪️tests/🔬️unit/🦀️.rs` (45382 bytes) to their own test target: about 242600 bytes and 3170 lines. Inferred from file sizes. Not checked: those tests use `use super::*`, so they may need public API. If they do, the next candidate is `📮️publication`, which depends on several crate-private helpers.

### g1-m15-686: accepted, p1 (energy kernel)

- Crate `semio-s-plugin-energy-engine-kernel`, manifest `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🌰️kernel/📦️packages/🦀️rust/Cargo.toml`.
- Measured: library test unit 275269 bytes and 4252 active lines, 26 files.
- Owner: ticket `26/09/06/ENERGY-PLUGIN-END-TO-END`.
- Mend: move `🧾️coverage` (with its tests) into its own crate. It imports only `crate::error` and `crate::model` from the kernel; `🌬️air-loop` and `💧️hydronic-plant` use its types and would depend on the new crate. This removes 36409 bytes and about 470 lines, leaving about 238900 bytes and 3790 lines (inferred). Tests can be split along this border.

### g1-m10-1102: resolved (draw scene paint)

- Measured: `semio-s-artifact-draw-drawing-scene-paint` library test unit is 250084 of 262144 bytes (reported 327981).
- Read: its `Cargo.toml` (changed 30.12. 21:50) builds the query tests as their own target `scene_query` (`…/🧬️schema/🎬️scene/🎨️paint/📦️packages/🦀️rust/Cargo.toml:48-50`), beside `scene_preparation`, `geometry_picking` and `placement`.
- Caveat: 95 percent of the limit, so it will come back with little growth.

## Replica edits refused as stale

Versions come from `.cache/f/held-stale.jsonl` (rows with reason `stale-writer`). The refused, winner and base texts are all stored and readable on the hub at `/Users/Shared/semio-store/v1/blobs/<first 2 hex>/<sha256>`; each hashes to its name (measured). In all three cases live is no longer the named winner: somebody has edited the file since. I did not choose between versions.

| Id | Refused | Winner | Live now | Is the refused change in live? |
|---|---|---|---|---|
| 3886 | `1c6699f7428f` | `a6f861642fb0` | `7e61654e192e`, 30.12. 21:22 | no |
| 3884 | `a663e52a8433` | `ed284944e76e` | `08619c318999`, 31.12. 02:51 | yes, reformatted |
| 3882 | `150b591410c8` | `22a56108cebe` | `1e2eb37b852d`, 30.12. 19:12 | yes, under another name |

### g1-server-3886: accepted, p2

- File `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎒️portable-catalog/🟦️.test.ts`.
- The refused edit replaced `manifestSchema` with `bindingSchema = new Ajv2020().compile(contract)` and added `expect(bindingSchema(picked.args)).toBe(true)`. Live has neither, and no Ajv check at all (read). So live differs, and the third-party check of this test is gone from it.
- Owner: the session on g1-m21 that writes this file.
- Mend: read blob `1c6699f7428f6229b31262bf7d96144c4da358d10e15345899de1a9dcc9b1764`, decide whether the schema assertion is still wanted, and write it anew on the current live file.

### g1-server-3884: resolved

- File `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/✂️section/🔺️cone/🟦️.test.ts`.
- The refused change (call `sectionCone` in place of `conicalCap`) is live: line 4 imports `sectionCone`, line 27 calls it.

### g1-server-3882: resolved

- File `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🌐️sphere-cut/cavity.test.ts`.
- The refused change added a `sphere(...)` converter instead of `as SphereCutSphere` casts. Live has the same converter as `fixtureSphere`: line 8, used at lines 16, 63, 122 and 161.

## Performance

### g1-m15-693: accepted, p1

- Read: still true. `🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🦀️.rs` is unchanged since 28.12. In `bulk_run` (lines 341-384) every loop calls `input.byte_at` and reports `run_items` per 'bulk page'; the file never calls `byte_work_demand` or `byte_span_work_demand`. For `PagedList` each `byte_at` is a tree lookup (`📥️decode/🫳️borrowed/🦀️.rs:71-85`).
- Owner: ticket `26/09/06/ENERGY-PLUGIN-END-TO-END` (reporter), code in the pack JSON module.
- Mend: quote and charge the source lookup before each access in `bulk_run`, `normal_step_demands` and `advance`; read one span per lookup through `byte_span_at` instead of one byte; extend `🎟️work/🧪️tests/🧵️string-runs.rs` with a paged source that counts quotes.

### g1-m21-757: accepted, p2

- Read: still true. `✏️s/🔌️plugins/🧩️puzzle/…/◻️2d/…/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml` (changed 30.12. 19:06) builds `gesture-scope` (lines 128-131) as a test target of the crate that depends on `stdio-pdf`, puzzle 3d and the rest. The test file is 52 lines and names only `semio_plugin` and `semio_ui_locale`.
- Owner: ticket `26/11/17/FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI`.
- Mend: give `🎯️gesture-scope.rs` its own small test package with only the dependencies it needs, and delete the `[[test]]` entry. Not measured: how far the dependency graph shrinks, since `semio-plugin` itself may pull much of it.

## Build and tooling

### g1-m03-627: accepted, p2

- Not reproduced, and not proven mended. The evidence log is not on this hub.
- Read: `…/🏗️build/🕸️graph/📥️load/🟦️.ts` changed after the report (30.12. 20:38); it now serves a task selection with `excludeDependencies` from a sealed generation (around lines 735-760). That path needs a sealed generation, and the report was for `NoLocalGeneration`. Not checked: whether an owner-only run still waits in `graph.host.plan` (`🏡️resident/🚪️client/🛰️plan/🟨️.mjs:469`).
- Owner: the build tooling (suggest stream `lean-builds`); reporting ticket `26/12/10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY`.
- Mend: let the fallback reader take an owner-only task from the project manifest without the graph slice worker, with a test where the one worker slot is held.

### g1-m15-692: accepted, p2 (flaky)

- Not checkable: the diagnosis file `bim-native-vite-image-diagnosis-1822.md` is in no ticket folder on this hub, and I found none of the run logs I looked for.
- Read: failed birth retirement exists (`🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts:313-318`, `🧱️fixed/🟦️.ts`, both older than the report). `🌱️birth/🧾️claim/🟦️.ts` changed after it (30.12. 20:10). Not checked: whether that change bears on this fault.
- Owner: ticket `26/11/26/GET-BIM-PLUGIN-WORKING-END-TO-END`.
- Mend: a test that injects a native creator failure ("No child processes") and then retries in the same process, expecting the image lease to be free; fix what it shows.

## Test

### g1-server-3888: accepted, p3

- The test is `remote-cache serve opens the store, announces its address in the chosen language, publishes progress and stops when cancelled` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🧪️tests/🟦️.ts`. Line 390 expects status 200 for an authorised `PUT /v1/cache/abc` of one byte into a fresh 1 MiB store. It got 503.
- Read: the test passes an environment without `SEMIO_CAS_ROOT`, so `serveRemoteCacheV1` opens the machine's real CAS store and ensures its volume (`⌨️command/🟦️.ts:136-140`). A host store failure other than lack of room is answered 503 "unavailable" (`💾️store/🟦️.ts:46`, `🖥️server/🟦️.ts:386`). The admission gate also answers 503 (`🖥️server/🟦️.ts:513`).
- Inferred, not proven: the test depends on the state of the machine's CAS store. The logs do not show the response body.
- Owner: stream `remote-exec`, ticket `26/12/27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE`.
- Mend: give the test its own `SEMIO_CAS_ROOT` below its scratch folder, and print the response body on failure.

## Design

### g1-m18-1335: accepted, p2

- Read: still true. The runner `…/🧑‍💻dev/🧪️tests/👥️two-human/🟦️.ts` (unchanged since 23.12.) has no seed or receipt handoff; `createArtifact` returns only an id (line 115). The ticket's `native-seed-acceptance-integration.md` says its proposal is not registered.
- Owner: ticket `26/10/21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE`. Mend: as that ticket designs it; contract notes in `native-seed-witness-linkage.md`.

### g1-m15-671: accepted, p2 (half landed)

- Landed on the TypeScript side: `recentWindowIds` in `🛂️manifest/🪟️view-context/🧬️schema/🔣️.json:30`, in the view-context parser, the shell reducers and the window-focus store.
- Missing (read): the Rust view model `🛂️manifest/🖼️view-model/🦀️.rs` has no such field, and the emission still has the single `window_config_authority` slot (`🧵️retained-command/🔄️full-operation/🦀️.rs:374`). No separate plan config read authority found. Not checked: the native wgpu focus owner.
- Owner: ticket `26/11/26/GET-BIM-PLUGIN-WORKING-END-TO-END`. Mend: the rest of `bim-plan-window-focus-integration.md`.

### g1-m15-669: resolved

- Read: the BIM release pass now issues compiler evidence: `🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts:40-62` (request, capture, publish, and failure if none is issued), `📸️compiler-proof.ts` (observation bound to the exact component), `🧾️bim-evidence/🟦️.ts`.
- Caveat: the ticket's `bim-native-release-evidence-0523.md` says no real compiled BIM run has confirmed it.

### g1-m18-1333: accepted, p2

- Read: still true. The store selector uses the authenticated placement (`…/🔒️enforcement/🏗️compiler/🟦️.ts:65`), while `📥️preflight.ts:30` and `🔠️case.ts:12` still prefer any registered child, and `🏗️build/⌨️command/⚙️runtime/🟦️.ts:60` and `…/📥️invocation/🛠️preparation/🟦️.ts:63` still ensure the lane. All unchanged since the ticket's audit `compiler-placement-ingress-audit.md`.
- Owner: ticket `26/10/21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE`. Mend: as that audit states it; it leaves one question open (whether a pending parent settlement is a global obligation).

### g1-m21-785: resolved

- Read: there is now an effect-funded admission with a quote and a receipt: `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🔀️exact-difference/🦀️.rs:27` (`admission_demand`) and `:37` (`admit` into a job slot), used by `🧩️component/🦀️.rs`; file changed 30.12. 22:21, after the report.
- Caveat: `admit` still runs the planner synchronously and charges one work unit for it. If that matters, it needs its own performance blocker. Tests not run.

### g1-m21-772: accepted, p2

- Read: the 4096-byte first-step admission is still there (`🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/🖥️room-editor.rs:402` and `:493`); the ticket's `PORTABLE-EXCHANGE.md` still records the gap.
- Not confirmed: the check that "rejects nonempty effects". I did not find it. The typed operation publication forwards effects to the outbox (`🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:648-660`).
- Owner: ticket `26/12/30/ACOUSTIC-SPATIAL-SOUND-SIMULATION-PLUGIN`. Mend: first a test that shows which check rejects the effect, then the ingress and download path that ticket designs.

### g1-m18-1319: resolved

- Read: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts:253-272` projects one product in a separate worker, terminates it on abort, and refuses a stale result by generation, revision and edit count. Used in `app.ts:3298`; worker side `edition-worker.ts:533`. Changed 30.12. 19:57, after the report.
- Not checked: whether a test covers it; none found in the artifact folder.

### g1-m18-1318: deferred, p3

- Reason: waits for the owning ticket to design partial-geometry provenance in the scene and selection contract. Today's detached panel keeps partial faces out of picking, so nothing is wrong on screen. I searched for such a provenance field and found none.
- Owner: ticket `26/10/21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE`.

## Seen on the way

`.cache/f/health.json` of the hub reports since 30.12. that publication of 303 deletes below `d/` is paused (`publish-paused`). I did nothing about it.
