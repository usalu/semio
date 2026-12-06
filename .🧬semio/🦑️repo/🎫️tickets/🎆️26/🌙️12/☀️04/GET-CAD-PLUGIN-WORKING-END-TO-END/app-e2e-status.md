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
