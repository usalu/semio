# Process two-human browser journey, 2026-12-08

## Status

**No browser verdict.** The Hub never came up: `repo run os-hub:dev` needs a 25 to 35 minute graph plan per attempt (1551 owners) and three attempts were stopped by defects fixed below or by live-tree churn from other agents. No browser was launched; no account or credential was touched.

## How the journey is wired

- Acceptance checks `two-human-en` / `two-human-de` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🎯️acceptance/🎚️config/🔣️.json`, step `collaboration-react`) run target `two-human` of `@semio-tech/framework-os-dev` with `--hub {hub} --serve {serve}` and `SEMIO_TWO_HUMAN_USER{1,2}_{EMAIL,PASSWORD}`.
- Implementation: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🟦️.ts`. Without the env or `--users`, `readHumans` falls back to the project's own development hub users (`user1@semio.dev`, `user2@semio.dev`, fixtures defined in that file, local hub only). No account creation and no real credentials are needed.
- The serve (`:6070`) is started by the journey itself (`withDevServe`/`ensureDevServe`); only the Hub (`os-hub:dev`, `127.0.0.1:8787`) must run first.
- The Process kind is `demonstrator/process3d` (program matrix pin `process: addStep`); run with `--kinds <kindId>` to restrict to it.

## Canonical-architecture gate fall-through (step 2)

- Cause: `repo ./📜️script.ts verify two-human` at the workspace root. `verify` first asks `dispatchOwnedScriptRoute` for a route `verify two-human`; the `two-human` target declared none, so the unknown lane fell through to `runGate()` (canonical-architecture over 5287 projects plus every test target). That is why the "journey" run printed the gate.
- Fixes: (1) `two-human` now declares `metadata.semio.workspaceCommand ["verify","two-human"]` so `repo verify two-human --hub ... --serve ...` routes to the target. (2) `verify` refuses any unknown lane (`run.unknown-verify-lane`, en+de) instead of silently running the whole gate and all tests.
- The gate's actual failure (`Build command Source escapes workspace`, thrown in `bindBuildCommandV1` from `projectWithDefaults` for a native owner target) does not reproduce: binding all 4140 `repo` commands of every project.json (`bindscan.mjs` in the scratchpad logic, run under the bun runtime) gives 0 refusals on the current tree; it came from a transient project declaration during live-tree churn. Not caused by this ticket's process plugin changes as far as the static scan shows.

## Hub provisioning blockers fixed (root cause)

1. `repo run os-hub:dev` refused: `reaches 1551 projects, more than the 1000 its budget allows`. Added the measured row `os-hub:dev` (limit 1700, observed 1551) to `🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json`.
2. Next attempt failed after ~27 min in graph planning with `Inference reference traversal capacity exceeded` (`🏗️build/👁️observation/📥️reuse`, `maximumValues` 1,048,576 for one inventory-reference capture of the hub's inputs). Raised `maximumValues` to 4,194,304 in that schema.
3. Execution of the third attempt (`hub-dev-2026-12-08-c.log`) failed in the plan-verified execution phase: `Import refused: 🌡️host-capacity/🟦️.ts imports ../⚡️caching/...unit-cache/🧵️lane/🏊️pool/📍️placement/🔌️real/🟦️.ts, which is not there`. A fresh uncommitted edit of `host-capacity/🟦️.ts` (disk image prediction, line 419) used `../⚡️caching/` instead of `../../⚡️caching/`; fixed the relative path. This breaks every `repo` command at its import gate, not just the Hub.
4. Fourth attempt (`hub-dev-2026-12-08-e.log`) was still in `graph.host.plan` after 2000 s when I stopped waiting; it is left running (`OS_HUB_PORT=8787 OS_HUB_DATA=/tmp/semio-hub-th repo run os-hub:dev`). Planning restarts whenever the live tree changes (24 of 181746 files changed during the third run).

## How to finish (exact commands)

1. Wait until `curl http://127.0.0.1:8787/` answers (the background `os-hub:dev` above), or start it: `OS_HUB_PORT=8787 OS_HUB_DATA=/tmp/semio-hub-th repo run os-hub:dev`.
2. `repo verify two-human --hub http://127.0.0.1:8787 --serve http://127.0.0.1:6070/ --locale en --journey edit --kinds <process3d kind id>` (or `repo run @semio-tech/framework-os-dev:two-human -- ...`). Uses the project's own development hub users `user1@semio.dev` / `user2@semio.dev`.
3. Reconnect/rename-conflict coverage: `--journey reconnect` (policy in `🧭️journeys/🧬️reconnect.json`), `--journey cross-undo`.

## Not done

- The local-equivalent fallback (two Chrome contexts against a dev route) cannot share a document without the Hub, so it was not built; the store-level convergence (4 Rust + 4 TS tests, `two-human-e2e-2026-12-06.md`) remains the only convergence evidence.
- Changes not verified by a run (the `verify` lane refusal, the `workspaceCommand` route and the budget and capacity bounds were only exercised through the planner reaching "plan answered and verified").

## Continuation (coordinator: keep going until the Hub answers)

- Attempt e finished its plan (about 2 h in total including two re-plans inside the execution phase) and reached the build of `@semio-tech/framework-editor-rs:wasm:prototype`, which failed with `wasm-bindgen 0.2.129 is required; run repo run workspace:deps-wasm` (`hub-dev-2026-12-08-e.log`). That is a missing prepared tool, not a product defect.
- `repo run workspace:deps-wasm` (`deps-wasm-2026-12-08.log`) then queued in the disk ledger for 15 minutes: Rust image 3.55 GiB free of 40 GiB (soft watermark 5.75 GiB) with 16.2 GiB promised to a command ahead; reclaim was futile (0 B freed, 17 of 22 reclaims futile). The hub build behind it needs far more room than the image has.
- I stopped both processes (`os-hub:dev`, `deps-wasm`) and killed nothing else. Port 8787 is closed, no app was served.

**Verdict: none (blocked by host capacity, not by the journey).** Remaining steps once the Rust image has room (about 16 GiB free) and `repo run workspace:deps-wasm` has completed: start `os-hub:dev` (plan is memoised now but still re-plans on live-tree churn), then the four journey runs (`edit` en, `edit` de, `reconnect`, `cross-undo`) with `--kinds` set to the Process3D kind.

## Second continuation (disk reported unblocked)

- Process3D kind: app id `s.process.process3d`; the creation-dialog kind id is read from the hub catalog (`kindOrigin` pin: `demonstrator/process3d`), so the first run goes without `--kinds` or with `--kinds demonstrator/process3d`.
- `repo run workspace:deps-wasm` (b): got past the disk gate, then failed in `cargo:install` (trunk) with `Cargo target belongs to a different compiler store` (`bindCargoTargetStoreV1`, receipt in the target store written by a different compiler store, most likely the shard-image relocation). Run serially after the hub plan, this needs the shard relocation owner to reconcile the receipt; not a Process defect.
- (c) then waited for 24.81 GiB on the Rust image while another command held 26 to 28 GiB; free space fell from 11.4 to 1.4 GiB (below the hard watermark 2.25 GiB) within 12 minutes, so the hub's cargo build cannot be admitted either.
- Planning: the `os-hub:dev` plan re-ran about 20 minutes (memo mostly warm) and, as before, every inner `nx run` child reloads the project graph ("Loading the project graph of 440cffa5563d", "Planning 1 targets") because the live tree changes continuously (6 to 24 of 181754 files per run), invalidating the per-run snapshot identity. This is the cause of the repeated multi-minute re-plans; a fix needs the child runs to reuse the parent's graph snapshot, which I did not attempt.
- Stopped my processes again; port 8787 closed. **Verdict still none.**

## Third continuation (deps-wasm and planning fixes landed)

- `repo capacity run --memory=3000 -- repo run os-hub:dev` (`hub-dev-2026-12-08-g.log`): total 21 min 51 s of task execution; 20 of 21 tasks passed (framework generators, `workspace:deps-wasm`, `deps-trunk`, wasm for editor, node-graph and surface, `os-hub-admin:build`, `s-dev-composition:generate`).
- **Planning time:** the outer plan took about 40 min (2713 s from start to the execution phase, memory-gated by other agents' grants: 3 active, 1 to 3 queued). After the execution phase finished, the failure handler started a second full graph read (`Loading the project graph of 440cffa5563d` / `Planning 1 targets`, still going after 5688 s, about 30 min more). So "child runs reuse the parent plan" did not hold for this run: the log shows the full slice read repeated (taken 871 of 1635 owners). Not profiled further; the first plan alone is above the 2 h limit set by the coordinator only when both reads are counted (about 95 min here, below it).
- **Blocking failure (new, root cause located, not fixed):** `os-hub:build-dev:prototype` fails after 0.026 s with `Native storage path escapes enforcing boundary`. Thrown by `requireNativeStoragePathV1(storage.backing.root, path)` at `🏃️process/📦️artifacts/🏗️native-build/🟦️.ts:388` (`withCargoArtifactPlanLedgeredV1`), which checks `policy.buildDirectory`, `policy.captureDirectory`, the observation output directory (or the manifest `output`) and `SEMIO_TEST_ARTIFACT_DIR` against `storage.backing.root`. With lanes relocated to shard images the backing root is the shard image while at least one of those directories still resolves under the home Rust image (or the reverse), so the relative path starts with `..`. This is in the shard-relocation work owned by the coordinator, so I did not change it blindly.
- Hub never started (no cargo compile of the hub binary happened); port 8787 closed; my processes are stopped.

**Verdict: none.** All four journey runs still pending; next step is fixing the backing-root versus policy-directory mismatch above, then re-running `os-hub:dev` (all 20 generator and wasm tasks are now warm).

## Fourth continuation (retry after per-owner plan persistence)

- Run `hub-dev-2026-12-08-h.log` (`repo capacity run --memory=3000 -- repo run os-hub:dev`, started at t=0): capacity wait about 4 min (3000 MB needed, 1800 MB free), graph plan about 7 min (t=300 s to 655 s; "plan answered and verified" at t=655 s), then execution failed at t=1256 s after 5 min 6 s of task time. Plan time is now far below the earlier 40 to 95 min.
- Instrumented `requireNativeStoragePathV1` (`native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts:47`): the error now names the path and the root (`... : <path> is outside <root>`). The boundary error of the previous run did not reappear; the build did not get as far.
- **New failure, confirms the checkout-alias hypothesis.** 13 tasks passed, 4 failed, 5 were not run (including `os-hub:build-dev`):
  - `framework-os-shell-rs:typegen`: `Cargo workspace path escapes repository: ../../.l/3f08/s/repo/🧰️framework/.../🖥️shell/📦️packages/🦀️rust/Cargo.toml` (`🗂️workspaces/🦀️cargo/🟦️.ts:55/92`, root `/Users/ueli/Documents/semio`).
  - `framework-editor-rs`, `framework-os-node-graph-rs`, `framework-surface-rs` `:wasm`: `Actual declared WASM producer and consumer required: /Users/ueli/.l/3f08/s/repo/🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust is outside the caller repository root /Users/ueli/Documents/semio and its original checkout /Users/ueli/Documents/semio` (`🏃️process/🕸️wasm/🔣️policy/🟦️.ts:91`).
  - Cause: the `repo ./📜️script.ts ...` children run from the snapshot lane `/Users/ueli/.l/3f08/s/repo` (a real directory, not a symlink) so the paths they derive from their own location are lane paths, but the issued caller capabilities say `workspaceRoot = originalRoot = /Users/ueli/Documents/semio`. The capability model expects the opposite inside a snapshot (`workspaceCallerV1`/`frozenOriginOfV1` in `📥️invocation/🧊️frozen-origin/🟨️.mjs`: `workspaceRoot` is the snapshot root and `originalRoot` the live checkout, derived from `SEMIO_SOURCE_SNAPSHOT_RECEIPT`). The issuer for these nx children runs live (no receipt) while the lane relocation starts the script inside the lane, so the capabilities never name the lane.
  - Fix belongs to the lane-relocation issuer: either issue the child's capabilities from inside the lane (`workspaceRoot` = lane, `originalRoot` = live, through the snapshot receipt) or stop running the script from the lane. A containment-only patch in the two checks (accepting the lane) would weaken the "same checkout" law, so I did not make it.
- Hub not started; port 8787 closed; no processes of mine remain. **Verdict: none.**
