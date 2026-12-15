# Replica Mass-Deletion Guard

> Superseded (2026-12-14): the module `🪤️deletion-guard` described here was never wired into the replica and has been removed. The wired gate is `🔁️replica/🧯️delete-breaker` (rate, share, root manifests, vacant worktree, peer quarantine, confirm, intents, audit, trash and restore; TS and Rust twins). Kept as history only.

Follows `worktree-wipe-incident-2026-12-08.md`: one machine's mass deletion must never propagate fleet-wide.

## Where deletions became events
- Only one place publishes a worktree deletion: the `deletions` list of `publishOnceV1` in `🔁️replica/🟦️.ts` (every tier, hints, hot set, sweeps, walks, ends there).
- Only one place applies incoming deletions: `worktree.removals` in `applyQueueWork`.
- Existing guards did not cover this: `🛑️apply-guard` is a disk-space rule, `stormChecked` only reports a republish storm, the pack gate owns `.git/objects`. So a new module was added, wired at both places.

## Design
Module `🔁️replica/🪤️deletion-guard` (schema first: `🧬️schema/🔣️.json`, texts `📖️texts/🔣️.json`).

- Policy (schema const): window 120 s; hold when the window holds more than 2,000 paths (`count`), or at least 50 paths and more than 5 % of tracked files (`share`), or a top-level root with at least 20 deletions in the window keeps no live file (`root`). `.git/` is exempt.
- `judgeDeletionBurstV1` is a pure function of per-root counts. Live files are only counted once a rule can fire.
- Outgoing: held paths are removed from `deletions`, never appended to the journal; local state keeps them as live, so the store still has every blob. Retries of the same path are not counted twice.
- Incoming: same verdict on `worktree.removals`; held deletions stay queued, files stay on disk. A peer without the guard cannot delete a tree here.
- Persistence: `.cache/f/held-deletions.json` (atomic replace, closed `Record` shape, invalid file reads as empty). Lost record: the next walk finds the same missing files and holds them again.
- Status: `StatusReport.held` (schema `Status`), `HELD` / `ZURUECKGEHALTEN` lines in `repo replica status`, `held` event, `repo replica held` lists.
- Commands: `repo replica held --release|--restore [--prefix p]` write `.cache/f/held-request.json`; the daemon consumes it on its next pass (`resolveHeldV1`).
  - release: publish held local deletions, let held incoming ones apply (allowed for 10 minutes so they are not judged again).
  - restore local: forget the applied row and queue it, so the follow rewrites the file from the store.
  - restore incoming: accept the peer's delete in local state, publish the intact file again as `put` on top of the delete (`base` null, so the stale-republish rule treats it as an edit).
- Known cost: a deliberate mass deletion is held by receivers too and needs a release on each machine; deletions in the 120 s after a burst count towards the same window.

## Files
- New: `🔁️replica/🪤️deletion-guard/🟦️.ts`, `🧬️schema/🔣️.json`, `📖️texts/🔣️.json`, `🧪️tests/🟦️.ts`, `🧪️tests/🐍️.py`, `🧪️tests/🧫️fixtures/🔣️.json`, `🧪️tests/🌪️scenarios.ts`.
- Changed: `🔁️replica/🟦️.ts` (guard wiring, `resolveHeldV1`, daemon request pass, `held` event, status type), `🔁️replica/🧬️schema/🔣️.json` (event enum, `Status.held`), `🔁️replica/🧮️operations/🟦️.ts` (status), `🔁️replica/⌨️command/🟦️.ts` (`held` operation, status lines), `🤝️shared-worktree/README.md`, `worktree-wipe-incident-2026-12-08.md`.

## Tests
- Unit/oracle (`🧪️tests/🟦️.ts`, 9 tests): 14 judge vectors, roots, exemptions, prefixes and record validity compared with the fixture expectations, the Python oracle (independent, set-based) and ajv (record and request schema).
- Scenarios (`🧪️tests/🌪️scenarios.ts`, 4 tests, two real replicas, private temporary worktrees and store): small delete published; mass delete held, receiver untouched; restart persistence; status report; restore; release then incoming hold, receiver release; receiver restore re-asserts files for the fleet; bilingual texts and argument parsing.

## Results
- `repo test-file` could not run: it fails before routing, for every file including untouched ones, with `Vitest config ... dev/cad ... is not loadable: Uncaptured implementation import refused ... @tailwindcss/vite` (plus a missing `GET-PROCEDURAL-3D-WORKING-END-TO-END/🗑️generated/trace.log`). Not caused by this change; most likely the tree under recovery.
- Fallback: the repo-managed bun (`.cache/b/t/m/bun/...`) ran the files directly. New: 9 + 4 pass. Regression: replica `🧪️tests/🟦️.ts` 74 pass; resilience 28; operator, heal, trust, agree, conflicts, local-only, vanished, apply-guard unit all pass.
- Failing, not related: `🧪️tests/🛑️apply-guard.ts` (expects 14 GiB free to be short, but the reserve of a 475 GiB volume is now 6.75 GiB, so the file is written), `🧪️tests/💾️store.ts` (`wantBlob` is not exported), `🧪️tests/🏁️race.ts` (needs `SEMIO_TEST_ARTIFACT_DIR`, only set by the runner).
- Not run: the live tree and `/Volumes/semio-store` were never touched. The new daemon code is not promoted; running daemons keep the sealed code until promotion.
