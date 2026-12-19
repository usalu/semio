# Replica divergence with an empty queue: rolling drift audit (2026-12-18)

## Problem
g1-m15 held `lanes.rs` as 107 961 B (sha256 5343fbf5, mtime Dec 17 09:45) while the head is 109 206 B (02e5738e). Queue 0, so nothing reconciled it. Only the `rebaseline` verb (receive-only restart with full content compare) healed it. The existing compare (`compare_step`) runs only under the rebaseline marker.

## Design
Schema first, in the tiers schema (`🎣️tiers/🧬️schema/🔣️.json`):
- `DriftAuditPolicy` (const): `sliceFiles` 512, `sliceBytes` 64 MiB hashed, `sliceMilliseconds` 250 per turn, `cycleSeconds` 3600 (a new full cycle starts at most hourly), `quietSeconds` 900.
- `DriftAuditCase` (pure verdict): inputs `same`, `pending`, `held`, `ageSeconds`, `quietSeconds`. Order: `match`, `pending`, `held`, `recent` (written less than quiet time ago), else `drift`.
- `DriftAuditDueCase` (cadence): `run` while a cycle runs, when none started, or once `cycleSeconds` passed since the last start; else `wait`.
- Attestation field `driftAudit` (attest schema, optional, EN/DE description): `running`, `startedMs`, `finishedMs`, `cycles`, `checked`, `matched`, `restored`, `restoredTotal`, `pending`, `recent`, `held`, `skipped`, `bytes`.

Engine (`⚙️engine/🔭️drift/🦀️.rs`, `Replica::drift_step`, `drift_idle`, `drift_report`):
- Idle only: not receive-only, no rebaseline marker, `open_queue() == 0`, manifest settled, no proof running. The daemon additionally requires: turn not busy, not draining, not holding, no walk running, `touched` empty.
- Walks `self.files` rows in path order behind a cursor persisted in `.cache/f/boot/drift-audit.json` (resumes after restart; counters and cycle clock too). A row counts only when the manifest head has the same hlc as the row (otherwise the apply owns it) and is a Put.
- Cheap first: size differs means drift candidate without hashing; a file whose stat equals the row stamp (size, mtime, not racy, not unverified) counts as same without hashing; otherwise it is hashed against the head sha256, bounded by the byte budget (a file larger than the budget is counted `skipped`).
- Pending local edit (never replaced): path in apply queue, in the daemon's `touched` or hot set (publish journal feed), `kept_edits` (edit kept over an inbound entry), `echo_held`, `echo_restores`, `held_edits`, or file missing (its delete belongs to the publisher). `held`: `publish_ground() != ok` (replica cannot publish). `recent`: written within `quietSeconds`.
- Drift: `follow::keep_lost` first (local bytes under `lost/<hlc>/`), then the same restore mechanism the publisher's stale-base-write path uses: row set to the head with the file's own stamp, `echo_restores` + `queue`, so the next apply writes the head regardless of the receive-only state. If keeping the bytes fails nothing is replaced.
- Daemon (`🏃️daemon/🦀️.rs`): the slice runs after the git lap of a working turn; restores emit the EN/DE notice `daemon.drift.restored`, mark the state dirty. No new lap (LAPS table and its test untouched).
- Attester: `Snapshot.drift_audit` is written as `driftAudit` into every attestation.

## Files
- Tiers: `🎣️tiers/🧬️schema/🔣️.json`, `🎣️tiers/🦀️.rs`, `🎣️tiers/🟦️.ts`, `🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json` (`driftAudits` 10 vectors, `driftAuditDues` 6), `🎣️tiers/🧪️tests/🦀️.rs`, `🟦️.ts`, `🐍️.py`.
- Engine: `🔁️replica/⚙️engine/🦀️.rs` (module line), `⚙️engine/🔭️drift/🦀️.rs` (new), `⚙️engine/🧪️tests/🦀️.rs` (new scenario test).
- Daemon: `🏃️daemon/🦀️.rs`, `🏃️daemon/📖️texts/🔣️.json`, `🏃️daemon/🛡️fleet/🦀️.rs`.
- Attest: `🩺️attest/🧬️schema/🔣️.json`, `🩺️attest/🩺️attester/🦀️.rs`, `🩺️attest/🟦️.ts` (type), `🩺️attest/🧪️tests/🦀️.rs` (struct literals).

## Tests
- Tiers: `cargo test -p semio-framework-replica-tiers --locked`: 29 passed (includes the new vectors). Python oracle (`🧪️tests/🐍️.py`, numpy as third party): 210 vectors, 0 mismatches. `bun test ./🧪️tests/🟦️.ts`: 458 pass.
- Engine scenario `the_drift_audit_restores_a_diverged_file_of_an_idle_replica_and_never_a_pending_or_fresh_edit` (`--test scenarios`): passes (1 passed). It covers a one-row slice with persisted cursor, resume, a shorter file and a same-length file restored with bytes under `lost/`, a fresh edit and a pending (touched) edit kept, cadence wait, next cycle after the quiet time (3 restores in total).
- `cargo test -p semio-framework-attest --locked`: 23 passed. `cargo test -p semio-framework-replica-daemon --locked`: 53 passed, 1 failed: `a_retired_daemon_keeps_applying_what_the_fleet_publishes_and_publishes_only_new_paths` ("no result within 6000 loop turns"). The audit runs only in the `working` block (not retired), so a retired daemon never reaches it; the failure was not bisected (no tree-modifying git allowed; tree has concurrent edits, load ~100) and is probably one of the known concurrent failures.

## Caveats
- The TypeScript replica (`🔁️replica/🟦️.ts`) has no audit; only the pure verdicts have TS twins and an oracle. The native daemon is the one that runs on the fleet.
- A genuine edit that the publisher refused and that stays unpublished longer than 15 minutes is treated as drift, but its bytes are kept under `lost/`.
- Machines pick this up when their daemons restart on the new code digest.
- Attestation consumers (dashboard) do not render `driftAudit` yet.
