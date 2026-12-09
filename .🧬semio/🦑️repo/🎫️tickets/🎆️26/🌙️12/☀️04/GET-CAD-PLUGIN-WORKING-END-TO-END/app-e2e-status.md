# App E2E Status: CAD Plugin (2026-12-04) — BLOCKED on host capacity

**Result:** not yet verified. No guest wasm built, no server on 6020, no probe run.

## Findings
- Old September commands are stale: `activate-cad-react-dev` / `serve cad react dev` no longer exist. Current names: `repo run @semio-tech/framework-os-dev:activate-cad-react-prototype --lang=en` and `bun ./📜️script.ts serve cad react prototype` (profile is `prototype|release`).
- `bun` is not on PATH; it lives in `.cache/b/t/m/bun/<hash>/` (scripts in this folder export it).
- `repo run` stalled ~40 min in "Reading the project graph slice" waiting for 6.5 GB (min 2.6 GB) of host capacity (shared machine, 9-10 active grants, 5-8 queued).
- Graph-free fallbacks are refused by design, not by missing config:
  - `bun ./📜️script.ts activate cad react prototype` -> "Original native caller capabilities required" (see 🗑️generated/direct-activate-refusal.txt).
  - raw `nx` -> "Original bounded Nx namespace required".
  Both require capabilities issued by `repo run`; forging them would defeat the control plane, so not done.

## Reproduce
1. `./📜️activate-cad-react.sh` (log: 🗑️generated/activate-cad-react.txt; ends with ACTIVATE-DONE)
2. `screen -dmS cad6020 ./📜️serve-cad-react.sh` (port 6020; log 🗑️generated/serve-cad-react.txt)
3. `bun 🐍️cad-interaction-run-probe.mjs` with `SEMIO_PROBE_RUNS` (see prior ticket 2026/09/15 DEV-CAD-REACT-E2E).

## Remaining
Everything above step 1; the activation was re-queued in the background and may finish unattended.

## Update 2026-12-05
- `repo run ...:activate-cad-react-prototype` re-queued; after ~50 min it passed capacity admission and cargo-manifest check ("Planning 1 targets") but is again cycling through "Reading the project graph slice" waiting for the single slice-worker slot held by other agents. Still running unattended; log: 🗑️generated/activate-cad-react.txt (ends with ACTIVATE-DONE).
- Probes reviewed against current source: selectors still exist (`data-surface-id`, `data-meshes-json`, `data-instances-json`, `data-guest-selection-json`, `data-engagement-preview-json`, `data-slot=window-body|engagement|engagement-step-heading|engagement-options|search-autocomplete`, "Actions" aria). Only the cad surface id is unknown (was `window:cad-play-building`); new `🐍️boot-surfaces-probe.mjs` lists live surface ids after boot so battery `surface` values can be filled in.
- Next on completion: `screen -dmS cad6020 ./📜️serve-cad-react.sh`; `bun 🐍️boot-surfaces-probe.mjs`; then `SEMIO_PROBE_RUNS=... bun 🐍️cad-interaction-run-probe.mjs`.

## Update 2026-12-05 (graph budget blocker fixed)
- Attempt 1 finished after ~2 h with EXIT=75, a genuine non-capacity refusal: `activate-cad-react-prototype reaches 1110 projects, more than the 1000 its budget allows` (log kept: 🗑️generated/activate-attempt1-budget-refusal.txt).
- Fix (root cause: no measured admission-budget row for this target, while the sibling `dev-cad-react-prototype` already has 1450): added `{"project":"@semio-tech/framework-os-dev","target":"activate-cad-react-prototype","owners":1450,"observedAtRefusal":1110}` to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json`.
- Attempt 2 re-queued; it repeatedly restarts the graph slice read ("Planning 1 targets", owner checks) because the shared tree keeps changing; still running, log 🗑️generated/activate-cad-react.txt.

## Update: snapshot source not usable
`repo run --source=snapshot ...:activate-cad-react-prototype` refuses ("Task ... is not declared by an owner of this checkout", 🗑️generated/activate-snapshot-refusal.txt): snapshot mode resolves the task in the owner's project.json, but `activate-<variant>-<renderer>-<profile>` targets are generated, not declared. Rerunning in live mode.

## Update: plan-stage memory stop (EXIT=75)
The snapshot activation reached "Planning 1 targets" and was stopped by the graph service: the owner-reading stage grew to 7895 MB > the 6553 MB a plan may use, with only 3512 MB available (16 GB host, shared). Message: run again when a machine with free memory serves the graph. Log: 🗑️generated/activate-snapshot-attempt-memory-stop.txt. Re-queued.

## Update: stale lock in snapshot
The snapshot run passed planning (2 stale tasks) and queued, but at task start refused: "lock file of dependency scope ♻️mit-bestand is out of date" (log 🗑️generated/activate-snapshot-stale-lock.txt). Ran `repo dependencies lock --scope ♻️mit-bestand` (rc=0, log 🗑️generated/lock-mit-bestand.txt; bun.lock content unchanged in git, so the live tree was already consistent and only the pinned snapshot was stale). Activation restarted on a fresh snapshot; again in capacity/graph queue.

## Update: nested grant too small (EXIT=1)
Fresh-snapshot run failed in planning: "graph-plan needs at least 2048 MB, but the enclosing grant ...:activate-cad-react-prototype holds 1605 MB" (the run grant is learned at 45% of default; a nested plan is charged to it and never queues; log 🗑️generated/activate-nested-grant-refusal.txt). Remedy per message: start the outer command with a larger grant. `📜️activate-cad-react.sh` now runs `repo capacity run --memory=4096 -- repo run --source=snapshot ...:activate-cad-react-prototype --lang=en`; queued in the machine-wide scheduler (position 1) for the 4 GB grant.

## Fix: task-operation run grant floor (root cause of the nested-plan refusal)
A task operation (`run`, `run-many`, `affected`) runs its graph plan nested inside its own grant; the grant was sized from history alone (45% of default = 1605 MB) while the plan needs >= 2048 MB, so the nested plan was refused at once.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`: new `estimates.nestedPlanFloorMegabytes: 2048`.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json` + `📏️decision/🟦️.ts`: closed schema and type accept the field.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts`: both `scaleHostRequestV1` calls (request and growth) take `floor = max(estimate.floorMegabytes, nestedPlanFloorMegabytes)` for operations of shape `tasks`.
- Test: `🌡️host-capacity/🧪️tests/🟦️.ts` (learning test) asserts the learned reservation stays >= the floor. Run queued: 🗑️generated/test-host-capacity.txt (ends TEST-DONE rc=N); result pending at time of writing.
- The `repo capacity run --memory=4096` wrapper stays in `📜️activate-cad-react.sh` until the in-flight activation (started with it) ends; then drop it.

## Update 10:52
- The wrapped run failed with a transient peer-edit SyntaxError (`withOwnedResidentCommandChannelV1` not exported by owned-execution barrel; since fixed by the peer, barrel line 11 exports it): 🗑️generated/activate-syntax-error-peer-edit.txt.
- Wrapper dropped from 📜️activate-cad-react.sh; the plain `repo run --source=snapshot ...:activate-cad-react-prototype` is running now and exercises the new nested-plan floor.
- host-capacity test first attempt: NOT RUN (no capacity grant in 900 s, not a failure); re-queued.
- 14:34 plain run stopped again by plan-stage memory (6674 MB > 6553 MB, EXIT=75); retried immediately.

## Test result (direct bun run, 🗑️generated/test-host-capacity-direct.txt)
`bun test ./…/🌡️host-capacity/🧪️tests/🟦️.ts`: 25 pass, 2 fail. The "Measured demand closes the loop" learning test (now asserting the nestedPlanFloor) passes. The 2 failures are unrelated to this change: (1) policy/catalogue coverage: operation "maintenance" is in the policy but not in the operation catalogue/tool registry (peer in-flight); (2) "optional disk recovery leaves the capacity queue" (optional-reclaims-decline: admitted instead of not-admitted; peer disk-admission work). `repo test-file` re-queued (🗑️generated/test-host-capacity.txt).
- 14:48 plain run EXIT=1 'Unrecognized Original tooling witness retained' (peer tooling work, 🗑️generated/activate-witness-error.txt); retried.

## Fix: "Unrecognized Original tooling witness retained"
- Producer: the retirement census in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🟦️.ts` (the cache collectors that run in the activation's admission phase: "Starting collector ..."). It walks `<tools>/use/*.json` (tooling-use witnesses, `.cache/b/t/m/use`, 21 entries at inspection, all valid) and refused the whole run when any entry's lstat/read/lstat stamps differed, its JSON failed to parse or it was otherwise unrecognized.
- Root cause: witnesses are written by other repo processes (`📥️use/🟦️.ts`: `writeFileSync(path,…,{flag:"wx"})`, non-atomic, briefly partial) and removed when their owner exits, concurrently with the census on this heavily shared machine. A witness caught mid-write or mid-release made the census throw although nothing was wrong (all 21 witnesses on disk validate: name = nonce.json, nlink 1, workspace root, toolkit root). Not a stale-witness, snapshot/live or tooling-change problem.
- Fix (writer, root): `📥️use/🟦️.ts` (same tools dir) now publishes a witness atomically: `writeFileSync(<dir>/.<nonce>.tmp,…,{flag:"wx"})` then `renameSync` to `<nonce>.json` (nlink stays 1); the temp is also removed in `finally`. Readers can no longer see a partial witness.
- Fix (census): the census skips dotted `*.tmp` names and reads each witness through `publishedWitnessReadV1` (replaces the earlier retry helper, retry dropped): ENOENT means the owner released it (`vanished`, skipped); a stat change between reads is still refused.
- Tests: `…/🧹️retention/📥️physical/🧪️tests/🕰️settled/🟦️.ts` (3 pass under bun: rename-published witness read whole with nlink 1, released witness vanishes, invalid JSON refused). Existing physical tests run directly under bun fail for environment reasons (ReferenceError `isToolsSetupAllV1` from a peer's in-flight edit; harness tests need the repo runner), so they are queued through `repo test-file` (🗑️generated/test-witness.txt, ends TEST-DONE rc=N).

## Fixes from the first nx task run (🗑️generated/activate-nx-task-errors.txt)
1. `Unowned artifact directory` for `.cache/b/p/m/infinite/prototype/fonts` and `.cache/b/p/m/browser/prototype/modules/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim`: both were pre-marker outputs (Nov 29/30, no `.semio-artifact.json`). Deleted (no legacy support). Publication itself is crash-safe: `executeArtifactPublicationV1` (`🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts`) writes the manifest into the capture temp dir first and renames it into place, so a published dir always has its marker; unmarked dirs can only predate the marker protocol. No code change.
2. `Selected Cargo test configuration is missing` (`.`, `…/🦀️native-transpile`, `✏️s/🧑‍💻dev/📐️cad`): `cargoNextestConfiguration` (`📚️library/🗂️workspaces/🦀️cargo/🟦️.ts`) requires `<repo>/.config/nextest.toml`, but the snapshot lane (`--source=snapshot`) did not carry it: snapshot `rootInputs` only listed `.cargo/config[.toml]` and dot-dirs are not roots. Fix: `.config/nextest.toml` added to `rootInputs` in `📸️snapshot/🔣️.json` and to the closed enums in `📸️snapshot/🧬️schema/🔣️.json` and `📸️snapshot/📋️inventory/🔣️.json`. Test: `📸️snapshot/🧪️tests/🧪️nextest-config/🟦️.ts` (enumeration contains `.config/nextest.toml`, not other `.config` files; in closure); with the existing root-config test 5 pass under bun.
Activation restarted with the fixes.

## Update 2026-12-06 03:50 (root cause of the endless slice read: optional graph cache full of pinned checkpoint packs)
- Observed: snapshot activation ran for hours with "0 restored owner checkpoints" after every worker handover/warden kill, i.e. no progress was kept. `.cache/b/g/m/optional.sqlite` showed `used_bytes 1065773967` of `maximum_bytes 1073741824`: the optional graph cache was full, so every owner-checkpoint publication was declined (quota `retained-quota`); 933 MB of it were `oc/` packs of the run's own selection scope (one record per pack, tens of MB each, several superseded duplicates).
- Root cause: `evictOptionalGraphLruV1` (writer open) retires other groups first and then the own group, but `retireBuildGraphOptionalEntriesLruV1` treated the pinned `oc/` packs of the held selection as untouchable in both tiers; with the 6 h dead-pin grace the own group could never shrink, so a full group declined all new checkpoints forever.
- Fix: `retireBuildGraphOptionalEntriesLruV1` gets `shedCheckpoints` (default false); the writer's own pass sets it, so the oldest pinned oc packs go only as far as the low-water target needs (newest packs stay). Files: `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts`, `📚️library/🏗️build/📥️inputs/💾️storage/🟨️.mjs`. Test: `…/🗂️members/🧪️tests/♻️lru/🟦️.ts` (13 pass under bun, new case "own-group pass of a full group sheds the oldest pinned oc packs only as far as the target needs").
- Also killed own stale live-mode `repo run` activations (pids 988, 23971) that competed for the single slice-worker slot; coordinator killed the 6.5 h snapshot run; restarted activation with the fix (log 🗑️generated/activate-cad-react.txt, stalled run kept as activate-quota-stall.txt).
- Second finding (same symptom, after the first fix): the fresh scope filled the 1 GiB optional quota again because (a) packs of a dead holder's scope stayed pinned by the 6 h grace against every group pass, and (b) re-saving a rediscovered owner (e.g. the 88 MB `framework-os-dev` owner) wrote a new pack while the superseded pack stayed until the 256-slot ring wrapped.
  - Fix (a): `OptionalPinsV1.graceGroups`; `retireBuildGraphOptionalGroupsLruV1` is now two rounds (strict, then grace-pinned groups when still above the target); live pins still hold. Test `…/🗂️members/🧪️tests/♻️lru/🟦️.ts` (14 pass).
  - Fix (b): `💾️owner-checkpoint/🟦️.ts` `flush` retires, inside the same optional publication (negative retained delta), every older pack whose records are all superseded by the new pack. Test `💾️owner-checkpoint/🧪️tests/🟦️.ts` (13 pass) + sibling 3 pass.
  - Evidence the fix works: after the new code loaded, the ledger fell from 1.07 GB to 0.59 GB, checkpoint packs of the live scope grew 31 -> 79, and the log shows restored owner checkpoints after each worker handover.

## Update 2026-12-06 06:55 (slice read now makes progress; owners round is the remaining memory blocker)
- With the quota/pin/supersede fixes the inventory restores from checkpoints across worker handovers (1226 of 1226 owners in ~25 min instead of never) and the owners round reaches "owners done 1116 of 1116".
- The plan then stops: stage "reading the owners (round 1)" grew to 7250 MB > the 6553 MB tree share (`treeShare 0.4` of 16 GB), only 3443 MB free (EXIT=75; kept as 🗑️generated/activate-plan-stop-7250.txt; host log also shows a SIGKILL at treePeak 7265 MB and a stage reading of 7913 MB at "owners done").
- Heap summary during the owners round (🗑️generated/heap/slice-heap-93716-*.json, 395 of 1116 owners): 2.4 GB heap + 1.7 GB external; 10.3 M nodes; 4.7 M strings = 917 MB; 1.89 M observation row objects (`Object.path -> string` 657 MB, kept by `Frame` scope maps `order` arrays), 870 MB of module code/closures baseline. Rows scale with the owners taken in one worker (a worker fresh after handover held 0.43 M rows), so the dominant consumer is the round-wide observation row retention (`👁️observation/🟨️.mjs` `DetachedScopeV1`/`LayeredScopeV1`), not a leak.
- Operational override tried next: `SEMIO_GRAPH_PLAN_LIMIT_MB=9800` exported by 📜️activate-cad-react.sh (documented knob `planStageLimitBytesV1`); whether the tree guard honours it is verified by the next run.

## Update 2026-12-06 08:30 (state at hand-off)
- Activation (with SEMIO_GRAPH_PLAN_LIMIT_MB=9800 exported by 📜️activate-cad-react.sh) is running unattended in the background (log 🗑️generated/activate-cad-react.txt, ends ACTIVATE-DONE / EXIT=n). It is throttled by the machine: swap 9.3 of 10 GB used, host warden "danger" holds, 6+ agents' builds competing; each worker handover now resumes from checkpoints.
- NOT done: serve on 6020, boot probe, interaction battery (they need the activation to finish: `screen -dmS cad6020 ./📜️serve-cad-react.sh`, then `bun 🐍️boot-surfaces-probe.mjs`, then `SEMIO_PROBE_RUNS=… bun 🐍️cad-interaction-run-probe.mjs`).
- Open root-cause item: the owners round holds ~4-5 M observation rows in one worker (see heap summary above); a bounded design (drop persisted rows after each owner, or hand over inside the owners round like the inventory handover) is needed so a plan stays under the 6553 MB tree share on a 16 GB host without the env override.

## Update 2026-12-06 17:00 (packed settle scope, override removed)
- Owners-round fix: `PackedSettleScopeV1` in `observation/🟨️.mjs` holds the rows of a settle round as 4-byte ids of the shared packed row store (deduped by id, units packed, conflicts streamed by digest with meaning read only for repeated identities). `SEMIO_GRAPH_PLAN_LIMIT_MB` override removed from `📜️activate-cad-react.sh`.
- Tests: new `observation/🧪️tests/🗜️️settle-packed` (sqlite oracle, retained entries bound, conflict parity) 3 pass; scope-rows 3 pass (bench heap delta negative), settle-backoff 3, settle-conflict 3, conflict 2, spilled-capture, owner-scale pass (direct bun after `repo test-file` was broken by other agents' in-flight edits).
- Activation restarted without override; log `🗑️generated/activate-cad-react.txt`.

## 2026-12-08 04:40 - Update since Dec 6 (activation still in flight)

Status: activation not finished yet; :6020 not served; boot probe and interaction battery not run.

Fixed, with tests:
- Graph plan memory: packed settle scope streams conflict detection (digest of identity, meaning read only on duplicate identities). The owners round passes under the cap with no `SEMIO_GRAPH_PLAN_LIMIT_MB` override. Tests: `settle-packed` (sqlite oracle for the distinct union, bounded retained entries, conflict parity).
- Authorizer source root: the compile program now uses the shared law (`readNativeCallerAuthorityV1` and `requireNativeCallerCheckoutV1`) instead of an ad-hoc check. Tests: foreign-workspace refusal in the authorizer tests, positive snapshot-lane case in the caller-root tests (frozen copy as repositoryRoot, live root as issued original).
- Unowned artifact directory self-heal: an unmarked leftover with no consumer lease and only bytes the publication would write is renamed to a retire area, logged in en and de, then deleted. A directory with any lease or foreign byte is still refused. Tests: retire, refusal, foreign-bytes (9 pass under `repo test-file`, run by the warden agent).
- Snapshot Nx artifact refusal ("Original Nx artifact or network selection changed"): fixed by another agent (`nativeNxChildEnvironmentV1` resolves through `machineRootOfV1`); the snapshot-lane test passes. End-to-end proof awaits the snapshot activation.
- Native-caller isolation: "actual native owner process receives original build mode policy and deadline" now uses a private repository workspace as original root and unsets `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`. `repo test-file`: 19 pass, 0 fail.

Activation attempts and why each died:
1. Stale 1.0.0 launcher: "exact managed workspace Source binding required". Fixed by rebuilding the launcher (1.1.0 first on PATH) and attaching the fixed images.
2. Promotion blocked by the promoter's stale post-crash inventory (fixed by another agent).
3. Authorizer compile: "Original authorizer Source root required" (fixed above).
4. "Unowned artifact directory" from pre-marker debris (self-heal above).
5. Snapshot Nx refusal (above).
6. Live-source runs repeatedly lost to other agents' in-flight edits (invalid catalog entry, edit-health waits). A snapshot run is immune.
Current: live run PID 49544 and snapshot run PID 53951 both reading the graph slice; the first to finish is kept, the other is killed by PID.
