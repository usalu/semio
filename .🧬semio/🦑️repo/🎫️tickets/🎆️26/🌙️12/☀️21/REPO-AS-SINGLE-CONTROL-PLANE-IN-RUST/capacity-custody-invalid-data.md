# `capacity grant … of holder process …: invalid data`

State: **the three cases (55a46524…/49316, 6cb4c5ce…/4044 and the one reported by another agent) remain unexplained: not reproduced, not fixed.** Two patches are prepared and not applied: one makes the next occurrence name its reason, one fixes other ledger faults found on the way.

## Occurrences (local time)

| grant holder | run | started | ended |
|---|---|---|---|
| 49316 | `20261222T005858146Z-49316-bpwyqe` (`🗑️generated/tests5.txt`) | 01:58:58 | 02:10:41 |
| 4044 | `20261222T015948256Z-4044-j4bcpq` | 02:59:48 | 03:15:05 |

## Established

- The bare text comes from `io::ErrorKind::InvalidData`, wrapped by `Runtime::holder_context` in `🎫️gate/📜️receipt/🦀️.rs`.
- The installed binary (`g/e0a8…`, Dec 20) has none of the stage names the tree added on Dec 21 ("grant read", "holder freshness", …): its `check` reports most refusals unnamed.
- Cargo grants carry no `retainReservation`: no lending, no attachments, no idle release on that path.
- Reading the code: only the holder rewrites a Cargo grant row (`revise_grant`); no TypeScript or second Rust writer of another holder's row was found.
- A missing or foreign row reads as the "vanished" refusal, not as this text. The installed binary contains that refusal (checked with `strings`), so no path that removes a row explains the three cases.
- No `--kill` of 4044 in `stop-requests`, no warden entry for it, no sleep or wake on the machine.

## Not reproduced

Scratch ledger (`SEMIO_HOST_CAPACITY_DIRECTORY`), installed binary, `SEMIO_DEBUG_INVALID=1`: 14 holders for 420 s, then 8 holders for 240 s beside short admissions in a loop. No refusal, no `invalid()` outside retirement traces.

## Open candidates (all inference)

- The writer lock check or a ledger directory check refusing once (bare in the installed binary).
- A row, holder or revision comparison in `check` refusing for a writer the code reading missed.
- A shared event: both failures lie next to a `repo cache gc` (02:10:27) or a `repo-mcp:install` attempt (03:14:50). Timing only.

## Other faults found (not the cause of the three cases)

Established by reading; the TypeScript ones are also shown by a test that fails without the fix.

- A TypeScript read judged a live holder with a heartbeat older than 30 s by an estimate, `now() - ps etime`, on top of the exact identity check. A reader delayed between `ps` and `now()` removes a live row. Rows without `startMs` were lifted with the same estimate (TypeScript and Rust status reader).
- Clock step: XNU moves `kern.boottime` when the calendar clock is set (`clock_set_calendar_microtime` in `osfmk/kern/clock.c`), while the anchor in `boot.json` stays because the uptime does not run backwards. A grant admitted after a step of more than 120 s, in either direction, carries the new boot instant and TypeScript readers remove it although its holder lives. The Rust gate removes rows only for absent pids.
- A handover adoption wrote the adopter's `pid` with the replaced command's `startMs`. When the two starts differ by more than 3 s the next TypeScript read removes the adopted row as a reused pid.
- The stress test "a live row was reclaimed" reclaimed waiter rows after 6 s of silence, while a waiter refreshes every 8 s. A test fault.

Writers of `startMs`: every Rust publication validates `Grant`, which requires it; every TypeScript admission validates it and takes it from the process table, except the handover adoption above. The schema already required it.

## Exit 0 after deleting a grant row

`repo capacity run -- sleep 45` on a scratch ledger ended with exit 0 although one grant row was deleted while it ran. Not explained. By the source no tolerance is intended and no check is missing: `check` answers a missing row with the "vanished" refusal, `finish_observation` does so again when `retire` finds nothing, and only the holder's own idle release (after 10 minutes) ends a grant quietly. The command takes two grants (a fingerprint probe, then the command), both announced as "admitted command"; the probe deleted the first row it saw and recorded neither which of the two it was nor whether the row was still there at the end. Run time (66.5 s with 20 s queueing and 45 s sleep) does not fit a deleted probe grant well either. A rerun that logs every grant id and its lifetime would decide it.

## Next occurrence

Run long commands with `SEMIO_DEBUG_INVALID=1`: the installed binary then prints a symbol backtrace at every `invalid()`, which tells `check`, `GrantAnchor::verify`, `try_acquire` and `Writer::verify` apart. It also prints one `RETIRE` backtrace per released grant.

## Patches

Both were applied to the tree on 2026-12-22 and compiled by the coordinator (one lifetime fix in `stress.rs`); ledger, fleet reader and stress tests pass.

`capacity-custody-reasons.patch`

- Names the changed field with old and new value, the holder freshness clause, an unwritten revision, a replaced ledger directory, a taken-over writer lock, an exclusive-store marker and a non-directory, in English and German.
- Tests: two Rust laws over `custody-drift.json`. `custody-drift.json` and `custody-drift.test.ts` are already in the tree (1 pass, 0 fail).

`capacity-custody-owner-identity.patch`

- A row that records `startMs` is judged by that identity; the estimate and every lifting of the previous format are removed. A row without `startMs` is held as a foreign row while its pid exists, and after that until its heartbeat is stale.
- One rule for the boot instant in both languages: a proven identity (same pid and creation time) is of this boot; `bootAtMs` decides only an unproven one. Cases in `boot-identity.json`.
- A handover adoption records the adopter's own `startMs`.
- Waiter staleness comes from `waiterStalePolls`, in the reader and in the stress test.
- Repairs the missing ports of the liveness test.
- TypeScript suites on a scratch copy: before 4 failures, with the new tests only 9, with the patch 1 (with a local Python for the foreign-row oracle, which found none on the scratch copy).

The remaining failure predates the patch: "a change of the grant definition raises the format identity" (`🪤️foreign-row`): `Grant`, `Handover`, `Phase` or `GrantFormat` changed without raising `Protocol.grantFormat`.

## Follow-ups made in the tree (2026-12-22)

### A grant that "still counted" after its release

`an_override_is_recorded_and_blocks_an_independent_physical_admission` dropped the `Grant` and expected its capacity back. `Grant` and `AdmissionReceipt` have no `Drop`: a row is released only by `retire` (or by `run_scope`, which ends in it), at HEAD as well. The test now releases through `grant.receipt.retire`, asserts an empty roster and names the wait reason on refusal. Crate run: 47 passed. Neither patch nor the identity rule was involved.

Open (read, not reproduced): in `Pending::attempt`, an error of `declare_ladder` after a successful admission drops the receipt, so the row stays while the process lives.

### Format identity: not raised

- The pinned fingerprint of format 10 is the definition of 1495e8afd44. Since then `Grant` gained `priority: lent` (cb12bded8d0) and `footprintUnknown` with its rule (d9a463a0f42). The meaning differs.
- The installed binary b9a889de embeds exactly the current definition under format 10. The dashboard daemon still running e0a8b1d3 embeds the one without `footprintUnknown`.
- Raising to 11 before the installed binary is rebuilt: the TypeScript of the tree writes 11 at once; the installed Rust refuses `binaryOutdated` while any live row of 11 exists, so its commands stop admitting. The new code holds the installed binary's rows as foreign "older" rows.
- Over-admission: a foreign row has no measurement, so after `memory.unobserved.afterMilliseconds` (5 min) it was charged `max(1024 MB, 25 %)` of its reservation. Fixed: `unobservedHostMegabytesV1` / `unobserved` never shrink a foreign row (shared case in `unobserved.json`, TypeScript and Rust). What remains: a foreign row is charged its reservation, not a resident set above it.
- Therefore raise it (schema, runtime schema, `fingerprints` fixture, `outdated.test.ts`) together with the next install, with no build live. The test "a change of the grant definition raises the format identity" stays red until then.

### Linux identity under a wall clock step

- The boot epoch of a Linux boot is recorded once per `boot_id` in `~/.cache/semio/boot-anchors/<boot_id>` (`SEMIO_BOOT_ANCHOR_DIRECTORY`); a creation time is that anchor plus the start ticks. Records keep `{pid, startMs}`.
- Rust `anchored_boot` (also `boot_epoch`), TypeScript `⚓️boot-anchor/🟨️.mjs`; numeric `ps` readers go through `processTableStartV1`. Cases from recorded file contents in `🔖️identity/🧪️tests/⚓️boot-anchor`, with a Python oracle.
- Not covered: identities kept as `lstart` text (warden pause receipts, owner-pool reaper, writer queue, sandbox owner, replica supervisor); `bootAtMs` of `🔖️identity/🐧️linux` (claimed by another agent); users with different home directories fix separate anchors, which agree until a step.
- No Linux run. The Rust test of the anchor is not compiled.

TypeScript (host capacity, identity subset): 40 pass, 1 fail (the fingerprint). Identity, termination and pressure-checkpoint suites: 12 failures outside these changes (source scans listing other files, zombie tests expecting an interface the module does not have, pressure-checkpoint ancestry).

## Unproven

- That any of these faults ever removed a row on this machine.
- The XNU clock step was read in source, not performed; that a process's recorded creation time does not move with the step is assumed.
- Rust nested borrowing still compares boot instants and would refuse (not remove) a parent grant taken before a step.

## Test crates to compile

1. `semio-framework-process-identity`
2. `semio-framework-capacity-decision`
3. `semio-framework-capacity-ledger`
4. `semio-framework-capacity-run-admission`

## Second round (2026-12-22)

### Done in the tree
- `Pending::attempt` retires the admitted row when `declare_ladder` fails (test `a_grant_whose_ladder_cannot_be_declared_is_retired_before_the_error_returns`, red without the fix).
- The `SEMIO_DEBUG_INVALID` prints are gone. `install-repo.sh` still exports the variable, which now does nothing.
- A zombie no longer holds capacity. TypeScript and MJS `processRecordAliveV1` read the process state; Rust `process_is_absent` answers true for a zombie (test `🔖️identity/🧪️tests/🧟️zombie-grant/🦀️.rs`, red without the fix).
- `GrantLadder` is a root of the runtime-subset generator, as the checked-in subset already contained it.

### Raising `Protocol.grantFormat` to 11 (prepared, not applied)
`capacity-grant-format-11.patch` is the whole raise. Applying it before `repo run repo-mcp:install` is unsafe: TypeScript runs from snapshots of the live tree and would write 11 rows at once, and the installed format-10 binary refuses `repo run` and `repo tools exec` while such a row lives (`binaryOutdated`, reproduced on a scratch ledger).

Rust reads the format from `🧬️schema/🗜️runtime/🔣️.json`, TypeScript from `🧬️schema/🔣️.json`, so the raise splits:
1. `patch -p1 -i capacity-grant-format-11-phase-1.patch` (Rust only; no running process sees it).
2. `repo run repo-mcp:install` in a window without other builds.
3. As soon as the new generation is active: `patch -p1 -i capacity-grant-format-11-phase-2.patch`.

Not free of refusals: between 2 and 3 a TypeScript admission refuses `binaryOutdated` while a format-11 row lives, and every long-lived TypeScript process started before step 3 keeps format 10 and does so until it is restarted. Old Rust processes hand off to the active generation by the self-reinstall route. The dashboard daemon (e0a8b1d3) writes and reads no ledger row; a dashboard client started before the install launches its runs with the old executable and needs a restart. The runtime-subset test is red between steps 1 and 3.

To make later raises safe: give every writer `grant_write_format` / `hostGrantWriteFormatV1` (both exist, neither has a caller) with the active release manifest, and let readers accept every format from that one up to their own. The first install of such a generation still needs one raise by the steps above, or none if it keeps format 10.

### Test state
- Rust: process-identity 9, capacity-decision, capacity-ledger 65+5+20, run-admission 48: all pass, no memory guard stop.
- TypeScript identity, termination, pressure-checkpoint, unobserved: 132 pass, 1 skip, 7 fail. All 7 also fail on a clone without this task's TypeScript edits: two signal-law tests, two pid-liveness baseline tests (other files), three `pressureCheckpointV2` requirements (birth after observation start, duplicate grant ids, grant that contradicts a birth on the path) that the implementation lacks while `v2.ts` is being reworked beside it.
- Format tests: one expected red (fingerprint) until the raise; with the patch all 14 pass.

### Open: Linux `lstart` identities
Warden pause receipts, the owner-pool reaper, the writer queue, the sandbox owner and the replica supervisor still compare `ps lstart` texts, which move with a stepped wall clock on Linux.

## Hypothesis: rows the installed reader did not know (2026-12-22): refuted

Idea: `e0a8b1d3` rejects a format-10 row with `footprintUnknown` or `priority: lent`, and that makes a grant read fail with a bare "invalid data".

Measured on scratch ledgers, both binaries shown to use them (a marker row appears in `capacity status`):
- `e0a8b1d3` lacks only `footprintUnknown` in `Grant` (`additionalProperties: false`); it knows `lent`.
- Another live row with `footprintUnknown`: `capacity status` exit 0 and the row is listed as foreign `invalid`; `capacity run -- true` and a running holder end with exit 0. With `lent` it is an ordinary row. `b9a889de` reads both as ordinary rows.
- Changing the holder's own row decides nothing: holders of `capacity run` and `tools exec` also end with exit 0 when their row is deleted within 42 s.

By reading, an own row the reader cannot read is foreign and answers with the "vanished" refusal, not with this text. TypeScript writes `footprintUnknown` nowhere; its writer is the Rust holder heartbeat, which `e0a8b1d3` does not have. The run records name no other rows, so timing cannot add or remove anything. The three cases stay unexplained.

## Safe raise (patch, not applied)

`capacity-grant-format-safe-raise.patch`: writers stamp `min(own format, grantFormat of <ledger>/reader.json)`, the oldest supported format (now 10) without one; readers read every format from the oldest to their own; the release receipt carries `grantFormat`; the installer copies the active receipt to `reader.json`. A ledger file instead of a path into the installation keeps the framework crates free of the repo product. After it, `capacity-grant-format-11-after-safe-raise.patch` raises the format in one step; the three earlier `capacity-grant-format-11*.patch` files are superseded.

Limits: a process of the older source still refuses a newer row (`binaryOutdated`) after the raise; an activation by an installer without this code leaves a stale `reader.json`; a newer format may only add optional fields, which a writer of an older format must leave out. Rust is not compiled. TypeScript on a clone: 58 pass, 1 skip, 3 fail; the same 3 fail without the patch (format fingerprint, and two `🚪️gate` tests on stale and pre-reboot grants).
