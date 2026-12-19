# 🪟️ Windows worker g1-m05: replica deadlock (2026-12-18, 17:37–17:42 UTC)

## Fleet communication
- `repo fleet mesh probe`: 19 of 19 roster peers answer ping (g1-m01…m08, m10…m18, m20, m21, g1-server).
- Not reachable by design: g1-m09 (never enrolled), g1-m19 (not in roster, offline 10 days).

## g1-m05 (windows, C:\semio)
- SSH gate answers; worker heartbeat 18 min old, worker record 13 h old (stage `native`, observe-mode warden).
- Boot phase `exhausted` after 8 tries, `exit 70`: `🤝️shared-worktree/🖼️fixed-images/📜️script.ts` cannot load `📚️library/🏗️build/🦀️cargo-closure/🛠️preparation/🟦️.ts`. That file exists in the shared tree since 07:00 local, so the Windows worktree is stale.
- Replica: health record pid 23432, code `1ec9f019…`; pending upgrade `4d59790e…` refused because its self-check hits the same missing module.
- Lock `alive: false` for pid 23432, journal last written 29 min ago, checkpoint 31 min ago, `resync.rebaseline: true, resynced: false`.
- Boot shim since 14:45 UTC: "found the worktree or origin held by a live daemon (74): waiting for it to end, no restart loop".
- Backlog over bound: g1-m19 7 637 880 events, g1-m02 21 013 events.
- Free disk 34.5 GB (floor 25.8 GB).

## What I ran
- `fleet mesh call g1-m05 restart-replica` → `{before: 23432, after: 23432}`: nothing replaced.
- `fleet mesh call g1-m05 rebaseline` → `{marked: true, already: true, restarted: {before: 23432, after: 23432}}`: marked, daemon not replaced.
- Status 60 s later: unchanged.

## Deadlock
The worktree is stale because the replica does not apply events. The replica cannot upgrade because the worktree is stale. The boot shim waits for pid 23432, which the lock already reports dead (likely a reused Windows pid or a hung process). The gate's restart and rebaseline treat 23432 as live and so never start a fresh daemon.

## Needed
1. On g1-m05: end pid 23432 (Task Manager or `taskkill /PID 23432 /F`) after checking it is the old replica `bun` process, then let the boot shim start the daemon; it will run the marked rebaseline.
2. Fleet fix: the gate's `restart-replica` must check the lock's liveness (start time and image, not the bare pid) and start a fresh daemon when the lock is dead; the boot shim must not wait on a pid the lock reports dead.
3. Roster: retire g1-m19 so its 7.6 M-event backlog stops pressing every replica.

## Follow-up (17:45–17:59 UTC)
- On g1-m05, `taskkill /PID 23432 /F` → "process not found": the daemon was already dead; the gate and the boot shim wait on a pid that no longer exists.
- `restart-replica` again → `{before: 23432, after: 23432}`: it reads the pid from the stale record and starts nothing.
- The boot entry (`🔁️replica/🥾️entry/🟨️.mjs`) does try fallbacks (store green code, last good, snapshots) but every candidate ends `early: exit 70`.
- `adopt c712136c…` (the only store snapshot that carried `🦀️cargo-closure/🛠️preparation/🟦️.ts`, sealed 17:45 UTC) failed after 397 s with "stream ended early": the snapshot was pruned from `/Volumes/semio-store/v1/bootstrap/code` while it streamed. At 17:59 the three newest snapshots lack the module or a `sealed.json`; snapshots live only minutes.

## Fleet defects
1. `restart-replica` and the boot shim trust a dead pid (Windows reuses pids); they must check the lock's liveness by start time and image.
2. `adopt` must pin the snapshot for the length of the stream (or stream from a private copy), since store pruning outpaces a multi-minute stream to a slow peer.
3. g1-m19's 7.6 M-event backlog should be dropped by retiring it from the roster.

## Fix (2026-12-18)

All paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/` unless stated.

### 1. A dead or reused pid was trusted
Cause: the gate (`🧷️sidecars/🕸️mesh/🟨️.mjs`: `replicaPid`, `meshDaemonFactsV1`, `meshBootStatusV1`) and the boot program (`lockHolderV1`, `clearReplicaTmpV1`) judged a daemon by `process.kill(pid, 0)`. On Windows that answers true for a pid that another process got, and for a terminated process that something still holds a handle of. The shims (`🥾️entry/🔵️.ps1`, `🥾️entry/🐚️.sh`) waited on `Get-Process -Id` or `kill -0` of the lock's pid alone. So `restart-replica` and `rebaseline` read `before = 23432`, found "a daemon that is not the old one" never appeared, and the shim waited on a pid that was not the daemon. On Linux with no daemon and no boot stage `restart-replica` threw instead of starting one.
Changes:
- New `🧷️sidecars/🕸️mesh/🫀️holder/🟨️.mjs` (+ `.d.mts`): the one liveness function `holderAliveV1(record, ports)`. A holder is alive only when its pid exists and the process table says the same process (creation time within 3 s of the lock's `startMs`; without a `startMs` the image must be bun, node, repo or deno). `gone` and `foreign` holders are absent. An unreadable table frees nothing while the lock is fresh (heartbeat within 60 s) and frees a lock nobody wrote for longer. `holderOfLockV1` reads the lock without blocking. The Rust lock (`🔒️lock/📖️read`) already judged by identity; this brings the gate and the shims to the same rule.
- Gate: `replicaPid`, `meshDaemonFactsV1` and `meshBootStatusV1` use it, so `restart-replica`/`rebaseline` get `before: null` for a dead holder and start a fresh daemon (`schtasks /End`, `/Run`). `meshRestartReplicaV1` on Linux with neither daemon nor boot stage now runs `systemctl --user restart semio-fleet-replica` instead of throwing. `gateVersion` and `meshGateVersionV1` 32 -> 33.
- Boot program: loads the same module (installed gate first, source tree second), `lockHolderV1`/`clearReplicaTmpV1` use it, and a new command `boot.mjs held --worktree <path>` answers by exit code (0 held, 1 not). Both shims poll that command instead of the bare pid after the 74 wait, and stop waiting when it says not held. `bootVersionV1` 54 -> 55.
Tests: `🧷️sidecars/🕸️mesh/🧪️tests/🫀️holder.test.ts` + fixture `🧫️fixtures/🫀️holder.json` (injected process table: reused pid, gone pid that still answers `kill`, foreign image, unreadable table fresh/old, tolerance edge; a Python oracle gives the same verdicts); `🧪️tests/🟦️.ts` (restart with a lock naming a reused pid starts a fresh daemon; Linux without daemon and stage); `🥾️entry/🧪️tests/🐕️liveness.ts` (the `held` command with a real lock); `🥾️entry/🧪️tests/🟦️.ts` (the 74 wait uses `held`).

### 2. `adopt` streamed a snapshot the store pruned
Cause: `meshAdoptStreamV1` read the snapshot file by file while the slow peer drained it, and `pruneStoreCodeV1` (`🛡️resilience/🟦️.ts`, called by the daemon's code sharing after each publication) removes every snapshot beyond the newest `codeKeep` (4) that no live origin attests and no pin names. A 6.5 minute stream outlived the snapshot; the first missing file made the writer `destroy()` the stdin, which the gate saw as "stream ended early".
Changes:
- Lease: `CodeLeasePolicy` and `CodeLease` in `🛡️resilience/🧬️schema/🔣️.json`; `readCodeLeasesV1` and the pruner honour a `.lease-<digest>-<token>.json` in the code directory whose `expiresMs` lies ahead (at most one hour; a torn or too distant lease pins nothing); expired lease files are removed. `meshAdoptLeaseV1` (mesh gate, `Policy.adoptLease` 120 s ttl, 30 s refresh) writes it; `meshAdoptStdinV1` takes it at creation, refreshes it while the stream runs and releases it at the end or on any error. A holder that dies leaves a lease that expires by itself.
- Early and clear failure: `meshAdoptStreamV1` checks that every file of the seal exists before the first byte (`snapshot incomplete, the file X is gone`, thrown before anything is sent, no lease left); a file that vanishes mid-stream ends the stream with a frame `X <path>` and `meshAdoptV1` fails with "the sender lost a file of the snapshot while it streamed: <path>" in both languages.
Tests: `🧷️sidecars/🕸️mesh/🧪️tests/🔒️adopt-lease.test.ts` (slow writer while the pruner runs with keep 1; lease released at the end; expired, too distant and torn leases; missing file before and during the stream; schema and gate policy agree).

### 3. The boot cycle could not recover from a stale worktree
Causes (all in `🥾️entry/🟨️.mjs`, `cycle`):
- The last-good code was a single file. `closureOfV1` followed only the static imports of the supervisor file, but the supervisor loads the replica by a computed path (`load("🔁️replica","⌨️command","🟦️.ts")`), so `<entry>/last-good` held the supervisor and nothing it runs: every start from it ended exit 70 (verified: 1 row for the real module).
- A failing last-good code ended the whole ladder (`return {kind:"none"}`): the local snapshots and the remaining store offers were never tried, so with a last-good copy present every fallback "also" failed the same way.
- A sealed code with a hole in its static imports was run anyway and failed with exit 70 (a daemon of a stale tree seals what it has: `importClosureV1` skips files that are gone).
Changes:
- `closureOfV1` now holds every source of the module (`🟦️.ts`, `📜️script.ts`, tests left out), its code sidecar scripts and the closure of their relative imports (`relativeImportsV1`, the same specifier rule as `sealCodeV1`).
- A failing last-good code no longer ends the ladder: the sealed codes at or above the pinned floor are tried next (the floor, not "never older than last-good", is the guard against ancient builds).
- `sealedMissingImportsV1`: a sealed code whose static imports from the daemon's start sources (supervisor, replica command, resilience, attest; type-only and dynamic imports left out, they load lazily: the full import closure has lazy ones that are missing in a healthy tree) have a hole is skipped with a bilingual note and refused for a while, without a run. The last-good code is checked the same way.
- `sealCodeV1` (`🛡️resilience/🟦️.ts`) refuses to seal such a tree (`incomplete-tree:<file> imports <target>`) through `missingStaticImportsV1`, so a stale machine stops publishing code that fails everywhere.
Tests: `🥾️entry/🧪️tests/📌️last-good/🟦️.ts` (complete last-good closure; broken last-good falls through to a whole snapshot; an incomplete snapshot is skipped without a run; relative-import cases from `🧫️fixtures/🕳️imports.json` with the Python oracle `🐍️oracle/🕳️imports.py`); `🛡️resilience/🧪️tests/🟦️.ts` (incomplete tree is not sealed).
Not changed: the pin floor. A pinned snapshot that is itself incomplete is now skipped instead of failing, but with every candidate at or above the floor incomplete the daemon still stays stopped until a complete snapshot is published and pinned (the `adopt` fix above makes that adoption possible).

### Retired machine backlog (g1-m19)
Cause: the compaction treats an origin that is off or silent for longer than `replica.compaction.staleHours` as no holder of the journal (`readHoldersV1`), but the backlog report (`🌊️backlog/🟦️.ts`, which writes `replica-status.json` `backlog.over`, `repo fleet status` and `repo doctor`) counted every attested origin, so g1-m19's 10-day-old attestation reported 7.6 M events behind on every replica.
Change (TypeScript): `readBacklogPlanV1` reads the holders of the compaction instead of all attestations, with the `staleHours` of the committed topology (12 h; this is what the compaction runs with, the 168 h of `compactionDefaultsV1` is only the off-by-default fallback). The roster was not edited. When the machine returns it resumes from the newest snapshot.
Change (Rust): the native lag reader `🌊️backlog/⌛️lag/🦀️.rs` keeps every attestation for the dashboard but counts only holders (`holds(wall, sync, now, stale_ms)`, `stale_ms` read from the topology JSON) in the `behind` rows and the worst origin that picks the tail ranges.
Shared fixture: `🌊️backlog/🧪️tests/🧫️fixtures/🫀️holders.json` (fresh, edge, just stale, 10 days old, sync off, clock ahead). The TS test (`🧪️tests/🟦️.ts`, with a Python oracle) and the Rust test `holder_tests` read it, and both assert that its `staleHours` equals the topology.

### Test regressions found by the coordinator, verified
1. Entry "never runs a sealed snapshot older than the code the store pins": not a regression of the sealed-code checks, caused by the donor reuse of the hydrate work (`donorDirectoriesV1`, absent at HEAD, 0 occurrences). Baseline: a probe on the installed boot program with the three variants current, donors disabled, and donors disabled plus my fallback checks reverted (`sealedMissingImportsV1` skip and last-good guard). Current ran the pinned code (`store`), the two other variants stayed stopped with the reason. So the donor rebuild, not my change, made the pinned snapshot runnable. The rebuilt code is exactly the pinned code (hash checked against its seal), at the floor and complete, so running it is right and the pin floor holds (the ancient donor never runs itself). The test now uses a donor with different bytes for "stays stopped" and has a third case where a donor with the same bytes lets the pinned code run, with the ancient snapshot never running. 
2. Healer "adopts the pinned snapshot on a retired peer": not caused by me. `🚑️healer/🟨️.mjs` and its test are identical to HEAD, and `meshAdoptStdinV1` at HEAD throws `no sealed snapshot` when the store has no `sealed.json` for the digest, exactly as now, so the round marked the adopt as failed. The fixture now writes the pinned snapshot into the store; 30/30.
3. Compaction "committed topology switches automatic on": not caused by me. At HEAD `compactionDefaultsV1.staleHours` is 168 and the committed topology `replica.compaction.staleHours` is 12; the test, the compaction source and the topology have no diff against HEAD for it. It was left as it is (a decision of the owner: align the topology or the default).

### Test runs
bun 1.4.2 `bun test ./<file>`: resilience 33/33; mesh gate 56/56, mesh `*.test.ts` 47/47; entry `🧪️tests/🐕️liveness.ts`, `📌️last-good`, `💀️dead-recovery`, `💧️hydrate.ts`, `🔬️real-module.ts`, `🚪️gate.ts`, `🧬️native.ts` and `🟦️.ts` pass; healer 30/30; backlog 8 pass 1 skip (native reader needs a built binary); status 3/3. Rust: `cargo test -j 2 -p semio-framework-repo-fleet-status-reader-replica` 9 pass (including `holder_tests`). Compaction: the one failure above.

### What rollout needs
1. The gate (mesh `mesh.mjs`, version 33, with the new `🫀️holder` and the adopt lease) and the boot program (version 55) must reach each machine; the boot channel and `adopt` ship both. g1-m05 itself cannot get them through its replica (the worktree is stale), so adopt a complete snapshot that carries the module (`adopt <digest>`; the lease keeps it for the stream) or run `boot.mjs install` from a complete checkout, then `restart-replica`: with the dead lock it now starts a fresh daemon and the marked rebaseline runs.
2. Daemons that publish code must run the new `sealCodeV1`, otherwise stale machines keep sealing incomplete snapshots; until then the new entry skips them.
3. Replicas that prune the store (`pruneStoreCodeV1`) must be the new code, or the lease is not honoured and an `adopt` from an old pruner can still lose its snapshot.
4. g1-m19: nothing to do on the roster; its backlog leaves the reports after `staleHours` once the replicas run the new report code. The native `repo fleet status` binary needs a rebuild to carry the same filter.
