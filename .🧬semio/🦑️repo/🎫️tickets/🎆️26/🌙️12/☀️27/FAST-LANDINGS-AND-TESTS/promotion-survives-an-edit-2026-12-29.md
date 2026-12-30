# A promote run survives an edit: `promotion-survives-an-edit-stage`

`X` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed`. 11 files on the live text, `after: []`, renews the tools, restarts `cache`. Every `.ts` parses and the Python oracle agrees with its vectors. **No test, type check or promotion ran.**

## Read

- **The capture loop of a promote run is not patient.** `X/🚦️trampoline` passes `generation`, and `X/📤️promotion/🟦️.ts:591` and `:593` skip the reread and the moved files for it. `:592` only stamps files moved since the run began as `stale`, so the last check (`:644`, `current`) then refuses.
- **The `generation` path proves no single moment.** A shared read session makes the ten tools read each file once, so they agree on shared files, but two files are read at different times. An edit between those reads gives a set that never existed. So it could not be taken as the proof.
- The group: `X/✅️verification/🏃️promote` stages all entries, then commits all or none; coherence compares the digests of shared files, not stamps (`X/🔀️partition/🟦️.ts:5-11`).

## What the stage does

**The moment** (`X/🕰️moment/🟦️.ts`, `sealedMomentV1`). Before any entry is staged, the closures of all entries are read into the session. A round takes an instant `t`, then looks at every held file: its change time is before `t` and it still holds the held bytes. Unchanged since before `t` and equal now means it held those bytes at `t`. A moved file is read again where it keeps its imports, else the captures run again. Only `ctime` counts, since a replicated file keeps the writer's `mtime`. At most 12 rounds or 5 minutes, else **nothing is published**.

**Never two moments** (`sealedOutsideMomentV1`, called in `X/📤️promotion` after each capture): every file of a staged entry must have the digest of the moment; a file the moment did not hold must be unchanged since before `t` and equal to the captured digest; else that entry is blocked and the group with it.

**A promote run** (`behind` with a moment): syntax and load then take as long as they take. Later edits do not matter. The receipt has no `exactSource` when the tree moved, and a line says a newer edit waits. A file deleted since stays in the tree with a `stale` stamp.

**A command that asks for the current sources** (no `behind`): a moved tree at the last check now takes the capture again (at most 6 rounds or 10 minutes, the session dropped), then ends as before. The capture, not only the moved files, is taken again: simpler than the stable reread, and syntax and load are still skipped for what did not change.

**Refusals** are appended to `refusals.jsonl` in the store (time, entry, first path, milliseconds, rounds), 200 kept; a success removes nothing.

## Order with the stages that share files

This one goes first (the hub cannot publish now). `publishing-holds-a-broken-file-stage` edits `📤️promotion`, `🔁️promoter` and `🚦️trampoline` and will stop with its "does not fit" line; it is rebuilt on top like this: its `exact` takes every place where this stage has `current===true` with `!behind`; `behind` disappears, because it means `wait` without `exact`; the moment and its check stay. `job-has-its-own-tool-store-stage` shares the trampoline and is rebuilt after that. The other job stages share nothing with this one. **Done since:** both are rebuilt on this stage; the landing order is in section 16.2 of `why-workers-refuse-2026-12-29.md`.

## Inferred

- Rounds after the first are quick (a stat per file, a hash only for a changed one), so an edit every five seconds should not stop the proof. Not measured.
- The first round adds one full capture of all entries before staging. Its cost under load 50 to 77 is not measured; it could be minutes.
- The stage cannot land itself through a promotion that the fault stops: until it is in the stored tools, the hub needs one quiet publication.

## Not sure

- **Whether every captured byte goes through the session.** If some read does not, the per-file check still holds (it refuses, it cannot mix), but a source that changes constantly and is read outside the session would refuse every run. I did not trace every reader in the authorizer capture.
- **Directory listings are not part of the proof.** A file that appears in a listed directory between the listing and `t`, and that no held file imports, can be missed or included. The bytes published are still of one moment.
- **Timestamps.** The proof needs `ctime` to move with every change: true for APFS and ext4; for Windows I rely on the runtime reporting the NTFS change time, not verified.
- **The load check** runs the bundle with the live checkout as its directory; a self-check command there can still see newer files.
- The existing trampoline tests give a fake promoter and no moment, so for them nothing changes; I did not check them one by one.
- `tool/data.json` as the unrelated file of the red test is imported by the fixture's entry, so it is part of the closure; that the test is red on live is read, not run.

## Tests

`X/🧪️tests/🕰️survives-an-edit/🟦️.ts` imports only what live has: the first test is red there (read). It also covers a syntax error and the command that asks for current sources. `X/🕰️moment/🧪️tests/🟦️.ts`: the four schedules of edits against the oracle, cancellation, the bounded list.

## Proof, prepared 29 December, 14:05 (nothing run yet)

`sh moment-night.sh` runs, one step after the other in the one hub slot, waiting while swap is above 9 GB or the load above 40: 1 the stage's own laws and `moment-read-past-session-check-stage`; m the measurements (`moment-measure.py`: time of the first reading cold and warm on live, ten runs before and after with two files rewritten all the time) into `moment-measured.jsonl`; 2 the red law on live; 3 the start code's main test in seven parts; 4 and 5 the 38 other sealed tests that touch what changes. Types come separately (`type-check-stage.ts`). The time under load is only measured if the hub is loaded then: run `moment-measure.py` once more by day.
