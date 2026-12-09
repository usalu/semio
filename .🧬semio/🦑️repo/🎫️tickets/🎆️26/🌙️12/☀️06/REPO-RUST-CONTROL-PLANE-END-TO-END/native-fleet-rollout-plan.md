# Native replica daemon: rollout to the fleet, then deletion of the TS daemon (plan, 2026-12-09)

Decision of the coordinator: roll the native daemon out to the fleet first, zero-touch, delete the TS daemon after every attestation shows native. Nothing of this plan is implemented yet; the first measurement of the last latency fixes and every cargo run of it are blocked (`repo install` rounds of other callers, foreign compile errors, see `replica-daemon-rust.md`). Each package below ends with its own tests, so it can start the moment `repo cargo` runs again.

## Order and dependencies

A (digest scheme) -> B (boot and health gate) -> C (verbs) -> D (consumers) -> E (rollout, attestation check) -> F (deletion).
C and D can run in parallel to A and B; E needs A, B, C, D.

## A. Code digest scheme and pinned build (fixes the `repo.digest` mistake)

Problem seen: the attested code of the native daemon was the sha256 of its binary, the fleet attests the digest of the TS sources of `🤝️shared-worktree` (`codeDigestV1`), which changed 14 times in 4 hours; the leader builds from the live tree and the build is thrown away when the digest moved.
Design:
1. The native code digest is the digest of the sources that make the binary: a sorted, path-and-bytes sha256 of the Rust crates and schemas the `repo` binary is built from (`Cargo.lock`, every `Cargo.toml`, `*.rs`, `*.json` schemas below `🧰️framework`), computed by one function in `🩺️attest/🧬️code` (Rust, with a TS twin and a shared vector fixture). TS edits no longer move it; Rust edits do.
2. The leader (admission: nobody runs the digest yet, first in the rank) first SEALS a snapshot of exactly those sources into the store (`code/<digest>/files`, seal with per-file hashes, the existing `code::seal` and `code::publish`), then builds from the sealed snapshot in a scratch directory, not from the live tree. The build is pinned: later edits do not invalidate it, and `the code changed while it was built` disappears.
3. The result is sealed as the binary of that digest (`bin/repo-<os>-<arch>`) and published; every other machine takes the `fetch` path of `native::fetch` (no build) after its self-check, so only one machine per platform ever builds.
4. `native/repo.digest` always holds this code digest, written only by `native::stage`; a hand copy of a binary without it is refused by the supervision (digest mismatch).
5. The attester compares the digest of the newest sealed offer, not of the live tree; fleet churn of unsealed edits is invisible until somebody seals.
Tests: shared vectors for the digest (TS and Rust agree on 8 trees), a scratch end-to-end (leader seals, builds a stub, follower fetches, both restart onto it), churn test (edits during the build do not restart the build).

## B. Boot program and health gate

1. `🥾️entry/🟨️.mjs` (boot version 12): on a machine without `engine` it asks the native manager first: `native/repo` present and digest file valid -> run it; absent -> fetch the offer of the store or wait for the leader (the old script daemon keeps running meanwhile).
2. Health gate (not a legacy fallback): the switch to native is made only when `repo replica self-check` of the native binary passed on this machine and the native daemon reported ready within the boot timeout; the gate writes `engine=rust` itself. If the native daemon later fails its health (no ready, health record stale, crash loop), boot removes `engine` and runs the script daemon; the reason is a health finding and a notice in both languages. The gate is symmetric: a machine on the script daemon retries the gate after the self-update interval.
3. Windows and Linux machines: the same boot program, the `.ps1` and `.sh` shims only pass through.
Tests: entry suite scenarios (native passes, native fails self-check, native dies after ready, absent binary), already 26 green as base.

## C. Verbs for the Rust CLI (TS command is the oracle)

Per verb: schema in `🔁️replica-verbs/🧬️schema/🔣️.json` first, texts en/de in `📖️texts`, handler, a fixture produced by the TS command on scratch trees (`🧪️tests/🧫️fixtures`), the Rust test that replays it byte for byte (`--json` output where the TS has it), and a Python or sha256 cross-check where a hash is produced.
| verb | TS entry | core it needs | size guess |
| --- | --- | --- | --- |
| `conflicts` | `conflicts()` | local ledger (`conflicts.json`), store listing, `--show/--out` retrieval, `--ack`, `--loser` | small |
| `verify` | `verifyV1` | fold of the store, drift list, `VerifyReport` | medium |
| `snapshot` | `snapshotV1` | snapshot writer exists in `📒️journal` (snapshots), hlc and fold | medium |
| `compact` | `compactV1`, `fleetCompactV1` | `🗜️compaction` crate exists, add the verb and the fleet variant | medium |
| `seed` / `join` | `seedV1`, `joinV1` | first publish and adoption of a machine (engine `open` + `adopt`), identity file | medium each |
| `adopt` | `🧲️adopt` | adoption of local files by content, 665 lines TS | large |
| `relocate` | `📍️relocate` | move of a worktree, 158 lines TS | small |
Order: conflicts, relocate, verify, snapshot, compact, seed, join, adopt.

## D. Consumers

1. Topology status (`🗺️topology/⌨️command`): call `repo replica status --json` (Rust verb exists) instead of `runReplicaScriptV1`; the `StatusReportV1` type moves to a schema type shared by both.
2. Provisioning (`🥾️provision`): `ReplicaSinkV1` becomes a type of the topology schema.
3. Disk recovery (`🧹️disk-recovery/🔌️real`): `fleetCompactV1` -> `repo replica compact --fleet`; the real port spawns the verb.
Tests: the existing TS tests of the three consumers run against the Rust verb output (same fixtures).

## E. Rollout (zero-touch)

The leader per platform (macos, linux, windows) builds and seals once; every machine fetches on its next maintenance tick (`entry_first` 30 s, then hourly), self-checks, passes the gate, restarts onto native. The attestation `code` of a native machine is the native digest; a view `repo replica status` lists engine per machine. Done when all 19 attestations carry the native digest and no machine reports `engine: script`.

## F. Deletion

After E holds for a day: delete `runV1` and its helpers, the `run` operation and supervisor boot child, the entry script-daemon path, the daemon-only modules the graph shows unreferenced, and the TS tests that start a daemon (list: `ts-daemon-deletion-plan.md`); keep the TS twins that serve as the oracle of the fixtures only if a language-agnostic runner still needs them (CLAUDE.md asks for two implementations of every feature; the third-party check of the Rust side then becomes the Python reference model). Boot version 13 without the script path.

## Risks

- Every file written in the shared worktree is replicated to all machines within a second: package B changes the boot program of every machine at once, so it ships last in its own boot version and only after its entry scenarios pass.
- Foreign breakage in other crates blocks `repo cargo` for hours; plan time accordingly.

## Implementation status (2026-12-09, written, NOT yet compiled or run: every `repo cargo` and `repo test-file` call of this machine waits for the `repo install` lock for more than 700 s; syntax of all new Rust files and of `boot.mjs` is checked with `rustfmt --check` and `node --check`)

### A. Digest scheme and pinned build (written)
- `🩺️attest/🧬️code/🦀️.rs`: `native_sources`, `native_digest` (sha256 over `path\0length\0bytes` of the workspace manifests, toolchain files and every `.rs`, `Cargo.toml` and `.json` below `🧰️framework`, tests, fixtures, build output and project metadata excluded) and `NativeProbe` (walk at most every 30 s). TypeScript edits no longer move the digest the native daemon attests.
- `🏃️daemon/🛡️fleet/🦀️.rs`: the attester reads `NativeProbe`; the first call still answers the installed digest; `snapshots` of the admission input now lists every sealed snapshot of the store that holds the native binary of this target (code a healthy daemon ran for 600 s is taken without a canary of its own).
- `🏃️daemon/🔄️update/🦀️.rs`: `pin` copies the native sources into `<entry>/native/source` (only changed files are written, vanished files are removed, `.cache` and `target` stay, the pinned tree must hash to the wanted digest); the build runs inside the pinned tree (`SEMIO_NATIVE_SOURCE`), the result is staged under the wanted digest. A worktree edit during the build can no longer cancel it.
- Tests written: python-computed vector of `native_digest`, TS/test/project-metadata edits do not move it, Rust and schema edits do (attest tests); pin keeps TypeScript out, rejects a moved worktree, removes vanished files (update tests); the updater test builds inside the pinned tree.
- The build script `native-build.sh` of this ticket changes into `$SEMIO_NATIVE_SOURCE`; whether `repo cargo` accepts a copy of the sources as its repository root is the open point to prove on the first build.

### B. Boot and health gate (written, boot version 12)
- `🥾️entry/🟨️.mjs`: `engine` file `script` (force script), `rust` (force native, as before), anything else or none is `auto`: the native binary runs only while `native/gate.json` holds a pass for exactly this binary (sha256). `gateNativeV1` fetches a missing binary from the most attested sealed snapshot of the store (hash-verified), runs `repo replica self-check`, records the pass or the failure (retry after `gateRetryMs`, default 600 s, per binary). An `auto` machine starts the script daemon while the gate runs in the background and hands over by itself (`reload`) when it passes; a native daemon that does not start writes a failed gate and the script daemon runs (the health gate, not a legacy fallback).
- Entry tests written: gate pass/fail/once-per-binary/fetch from the store/`script` switch (`gateNativeV1`, `nativeEngineV1`), and the end to end hand over of an `auto` machine to a fetched native binary.

### C. Verbs (schema first, TS is the oracle through the shared fixture `🧪️tests/🔣️.json`)
- Done in code: `conflicts` (local and store ledgers, `--json`, `--loser`, `--show/--out`, `--ack`, ISO time), `snapshot`, `compact` (new crate `semio-framework-replica-operations`: `fold_store`, `snapshot`, `compact` with unit tests), `seed`, `join` (engine based: identity file, lock, `publish_all`, refuse of a differing tree, follow until the queue is empty; end to end test seed -> join -> snapshot -> compact). 12 new cases in the shared fixture run against the TypeScript command and the Rust verbs.
- Open: `verify`, `adopt` (also `join --adopt`), `relocate`, and the fleet variant `compaction` (the disk-recovery consumer needs it: 386 lines of TS with attestation holders, trash and blob reclaim).

### D. Consumers
- Topology status: now runs `repo replica status --json` of the native binary (`runNativeReplicaV1`, `SEMIO_REPO_BIN`) and owns its report type; no import of the TS replica module left in `🗺️topology/⌨️command`.
- Provisioning: `ReplicaSinkV1` replaced by the topology's own `KitEventV1`/`KitSinkV1`; no import of the replica module left in `🗺️topology/🥾️provision`.
- Open: disk-recovery compaction (needs the `compaction` verb).

### E/F. Rollout and deletion: nothing done; needs a release build that installs.

## Fleet compaction (verb `compaction`, library, disk-recovery consumer)

Landed (verified through `repo cargo` and `repo test-file`):

- New crate `semio-framework-compaction` in `🤝️shared-worktree/🗜️compaction/` (twin of `🗜️compaction/🟦️.ts` and `fleetCompactV1`): snapshot refs read from the tail with the streamed fallback, `scan_snapshot`, `estimate_events_behind` / `snapshot_saves`, holders from attestations (`attest.json`, `retired.json`), `plan_retirement`, `retire_segments`, `prune_snapshots`, blob reclaim through `v1/trash` with the re-read of the events appended meanwhile and the mtime check (hooks `scanned`/`between` for race tests), the store-wide `compaction.lock` (atomic mkdir, heartbeat by touching the lock directory, takeover after two hours: the same protocol as the TS, so a mixed fleet is safe), record, store report, litter sweep and `fleet_compact` (plan and apply, cancellable, progress events). `operations::snapshot_of` and `journal::segment_capacity` were added for it.
- Verb `repo replica compaction (--plan | --apply) [--no-blobs] [--json] [--origin <id>] [--store <path>] [--worktree <path>]`: schema first (`Verbs.compaction`), bilingual texts reuse the replica catalogue, exit 1 for locked/refused/aborted. `--origin` lets a caller without a worktree (the disk-recovery) name the origin; `--json` prints the result.
- Consumer: `compactReplicaStoreV1` in `🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts` now spawns the native binary (`SEMIO_REPO_BINARY`, else `repo`) instead of importing the TS replica.
- Tests: 13 Rust crate tests (tail/stream cursors, plan with holders, blockers and age, retire prefix, blob reclaim, race with a publish, dead trash, conflict-kept blobs, lock and takeover, record and report, event estimate, litter, whole compaction, cancel); 7 fixture cases in `replica-verbs/🧪️tests/🔣️.json` (6 run by both engines, `--json` by Rust only). Results: compaction crate 13 passed, replica-verbs 8 passed, TS fixture file 35 passed.
- Open: the disk-recovery tests that call `compactReplicaStoreV1` for real (`🗃️replica-store/🧪️tests/🟦️.ts`, the `replica-store` writer and the `locked` case) now need a built `repo` (`SEMIO_REPO_BINARY`); a full `repo` debug build was blocked twice by other agents' live edits (`repo-cache-custody` E0308, then `semio_ui_tui_frame` unresolved in the dashboard keys crate), so that consumer path is unverified. The kill-in-the-middle test still drives the TS `fleetCompactV1` through its own child script and must move to the native binary when the TS daemon is deleted.

## Update 2026-12-09 (afternoon): verbs landed, crate split, p95, self-update proven

Proven on g1-m03 without any help: the pinned build ran by itself (updater copied the native sources to `native/source`, built through `repo cargo`, staged the binary under digest `937a12df...`), the daemon is the native `native/repo replica run --handover` since 08:30.

Tests (all through `repo cargo` / `repo test-file`): attest 11, daemon 24, operations 4, verbs (Rust) 9 with the shared fixture, verbs fixture on the TS engine 29 -> 35 after the compaction cases, entry suite 28. 

Verbs ported (TS command = oracle): seed, join, snapshot, compact, conflicts, compaction, verify (now with the stage-of-the-index check through the git stage and the list of paths the path policy refuses), `join --adopt` (plan, content-based classification with journal and git evidence, set-aside into `lost/`, resumable steps, report json and markdown validated against the adopt schema) and relocate (phases, marker in both trees, images carried).

Crate split (gate: 273835 of 262144 bytes): `replica-verbs` (core: schema, texts, parse, Voice, Context, identity, undo, confirm, status, run, self-check, time), `replica-join-verbs` (seed, join, adopt), `replica-verify-verbs`, `replica-store-verbs` (snapshot, compact, compaction), `replica-conflict-verbs` (conflicts, relocate), `replica-verbs-conformance` (the shared fixture and the end-to-end scenarios; test-only). No re-export shims.

Known gaps of the adopt/relocate port: the engine of the Rust daemon emits no events to the adopt journal, so `linearised` and `issues` of the report stay empty; relocate does not wait for the fleet to agree (`--wait` only waits for the old daemon to stop) because the Rust CLI has no fleet report yet; the cursors and the clock of a relocated machine are re-derived from the store, not copied; a dry run reads names that are not NFC under their old names.
