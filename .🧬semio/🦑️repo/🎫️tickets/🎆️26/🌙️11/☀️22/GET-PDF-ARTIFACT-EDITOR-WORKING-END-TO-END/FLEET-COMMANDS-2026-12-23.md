# Fleet commands, 2026-12-23

Short names: FS = 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status; READY = …/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready.

## Error 1: `repo fleet why-not-ready` "store could not be read" after 5.1 s
- Cause: the native command reads all 22 origins one after another under the store gate's 5 s probe deadline, and reports the expiry as `store-unavailable`. The store is healthy; the TypeScript reader answers in 15.7 s.
- `FS/🩺️why-not-ready/📦️roster/🦀️.rs` (bounded batches, `store-timeout`, `RosterFlight`, tests) was never declared as a module, also not in git history.
- Change (Rust): roster wired into `read`; own deadline for the whole observation; a timeout is `store-timeout`; no partial rows.

## Self-reinstall E0432 `unanswered`
- Cause: a half-written change of 2026-12-22 05:45-05:52 in `READY/🩺️workers` (per-origin patience). `unanswered`, `read_parallel_within`, `originMilliseconds` and `slow-origins.json` existed nowhere (git history, live tree, run snapshots).
- Change: `unanswered` (📐️observation), `read_parallel_within` (dashboard fleet 📂️store), test vectors + asyncio oracle. An unanswered origin is not published and marks the collection incomplete.

## Error 2: "exact declared managed workspace generation path required"
- Cause: the installed launcher (`~/.local/share/semio/launcher/bin/versions/neutral-112537/repo`, 2026-12-06) is older than `foreignWorkspaceState` (2026-12-22). Its binary contains the old message and no `namespaceForeignState`. The source already answers with the bilingual `namespaceForeignState` text (which variable to set, or `repo dependencies sync --all`) and has a fixture for the neutral-consumer case that applies here.
- No source change. The state root is not chosen automatically: a checkout with `.cache/b` keeps `.cache` by declared rule. Needed: reinstall of `repo` (blocked until E0432 is gone).

## "No fleet store is configured" with SEMIO_MACHINE_STATE_DIRECTORY set
- By design of the path rule: the variable moves every `.cache` path, including `.cache/f/machine.json`.
- Missing: `~/Library/Caches/semio/state/3f08bbea/f/machine.json` (fields `version, originId, groupId, key, storeRoot`). It exists only under `<checkout>/.cache/f/`. Not copied or moved.
- Read-only workaround: `SEMIO_STORE_ROOT=/Volumes/semio-store` (no identity; authenticated operations still need the record).

## MUST apply after the sealed promotion (sealed JSON/TS, not edited)
Without these the new Rust panics (`why-not-ready`; fleet `workers` collection). Apply BEFORE reinstalling `repo`.

1. `FS/🩺️why-not-ready/🔣️.json`
   - in `policy`: `"roster": {"description": "EN: How long one observation of the whole worker roster may take over a slow network mount. DE: Wie lange eine Beobachtung des ganzen Worker-Verzeichnisses über eine langsame Netzfreigabe dauern darf.", "deadlineMilliseconds": 30000}`
   - in `errors`: `"store-timeout": {"en": "The fleet store did not answer in time; no worker is reported.", "de": "Der Flottenspeicher hat nicht rechtzeitig geantwortet; es wird kein Worker gemeldet."}`
   - add `"store-timeout"` to the report's `error` enum.
2. `READY/🧬️schema/🔣️.json`: `WorkerReadPolicy.const` gets `"originMilliseconds": 15000` (and its property/required entry if the definition lists them).
3. `FS/🩺️why-not-ready/🟦️.ts`: add `"store-timeout"` to `FleetObservationError`'s codes and throw it when `Date.now()` passes `policy.roster.deadlineMilliseconds` between two origins (TS has no deadline today).

## Why no fleet machine is ready (read-only, TS reader, ~13:22 UTC; store records only)
| Cause | Origins (g1-) | Who |
|---|---|---|
| Stage `fleet-host`/`native` held: macOS grant not settled (`stage-held`) | m02 m07 m17 m22 | operator: settle grant, release in `✋️holds/🔣️holds.json`. No file in this checkout emits `stage-held` or holds that file |
| Readiness loop stopped while machine alive | m03 | restart of its agent/machine |
| Sync switched off, held by healer | m04 | operator |
| No sign of life | m05 (538 min) m06 (2239) m12 (1827) | power on / restart |
| Readiness role off (`SEMIO_READY=off`) | m01 | operator |
| Retired | m19 | operator |
| Never published a record | m09 | setup on the machine |
| native: E0432 `unanswered` | m18 | repo code (fixed here) |
| native: cargo error in `semio-framework-repo-cache-custody` | m14 | repo code or tree skew, not analysed |
| native: operation catalogue differs from authored | m08 | repo source/tree (`💻️client/🔌️mcp/🔨️build/📦️release`), not analysed |
| native: `build:neutral-child` exit 124 (no progress 40 min) | m10 | repo build or that machine, not analysed |
| native: live tree not promotable, no compatible green generation | m20 | follows from a tree that does not load; a green generation must be published |
| native: needs 27890 MiB, 19040 free | m16 | operator: free disk |
| tools: `port.withJournal` not a function | m11 m15 | repo code/tree skew; the function exists here |
| tools: `rebirthUndersizedDarwinCompilerChildV1` not a function | m13 | repo code/tree skew; exported here |
| ready, not serving while promoting; tools: "Native FSEvents UUID unavailable" | m21 | transient promotion; FSEvents fault is machine or repo, not analysed |

No worker needs a new fleet credential according to these records.

## Checks

- Passed: `python3 -I READY/🩺️workers/🧪️tests/🐍️slow-origins.py` (3 cases); `python3 -I FS/🩺️why-not-ready/🧪️tests/📦️roster/🐍️.py`.
- Queued at 14:27 behind about 16 runs, not run when this was written. No Rust line here has been compiled.
  - `CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" fleet-commands-test test --no-fail-fast -p semio-framework-repo-fleet-readiness -p semio-framework-repo-dashboard-fleet -p semio-framework-repo-cli-fleet-command` (log `🗑️generated/cargo/fleet-commands-test.log`)
  - `CARGO_GATE_PRIORITY=5 sh "$T/gate-run.sh" fleet-launcher sh "$T/fleet-launcher-check.sh"` (log `🗑️generated/cargo/fleet-launcher.log`; builds the current launcher into `🗑️generated/launcher-check`, then `TestWorkspaceForeignState`)
- Expected until the JSON above is applied: the why-not-ready tests that call `read` fail on "bounded roster observation".
- Then still to do: run `🗑️generated/launcher-check fleet status --section=hosts` without the variable and expect the `namespaceForeignState` text.
