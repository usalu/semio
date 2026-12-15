# Replica fix hand-off (sonnet-replica-2, 2026-12-14)

## Request to the receiving writer

Please integrate the pieces of this folder into the replica engine, the TS replica, the tiers and the store-gate, run the tests (list below), and ship the binary. Origin g1-m03 stays retired until then: I will lift it with a probation only after your binary runs on the fleet (m14, m01, m12 attest it) and `.cache/f/boot/resynced.json` on m03 is removed. I stop editing the live replica files here: while m03 is retired its edits to existing paths never publish, and every re-merge into the live tree is overwritten by the next whole-file put. This hand-off (new files, which do publish) is the delivery.

The diff in this folder applies cleanly (`patch -p1 --dry-run`, 17 files) onto the current heads: g1-server's engine, engine tests, follow adapter, TS replica, materialise and tiers (19:41 to 19:54 versions) and git HEAD for the store-gate files.

Origin g1-m03 is retired and cannot publish edits to existing paths, so these pieces live here as files. Every concurrent writer that publishes a whole-file version of an engine file overwrites them (m12 did so at 18:54 and 18:56). Apply them in one pass and publish from a machine that is not retired.

## Status

The authoritative, current status is `status-20261214-2005-final.md` in this folder (what is verified on which tree, what is not and why, failures that belong to other writers). The earlier `status-20261214-1945-*` file has the killpoints memory analysis (store-gate probe leak and its fix).

## Files in this folder

- `handover-20261214-195439-pieces-against-g1-server-head.diff`: unified diff of my working files against the current head of every path (g1-server engine and tests, m12 TS replica, m15 follow, m12 tiers); the tiers part is pure additions on m12's versions. Applying it to a tree equal to those heads yields my files. Paths are relative to the repo root.
- `handover-20261214-195439-bases.json`: per path the head used as base (origin, hlc, sha12, changed, added, removed). Paths with changed=false are already shipped.
- `reapply-scripts/reapply-tiers.py` (with `tiers-pieces/*.patch`): merges my tiers pieces onto the current head of each of the 7 tiers paths with `git merge-file` (plain files, no repository change); the three real conflicts (schema `required` list, TS test import line, fixture keys) are resolved by the script. Fails loudly on any other conflict.
- `reapply-scripts/` (the other scripts): idempotent, marker-based scripts that insert each piece into whatever the file looks like now. Use them when the diff no longer applies because the file moved. Set `SEMIO_ROOT` to the repo root.

## Rules

1. Rule 1, stale revert (engine publish loop, `follow::keep_lost`): a daemon must not publish content equal to an earlier version of the path (a blob in the path history) unless it proves a local edit after its last sync (`unproven_revert_is_stale` and `history_holds`). Otherwise it follows the head and keeps the bytes in `.cache/f/lost`. TS twin: `unprovenRevertIsStaleV1`, `historicV1`.
2. Manifest never ahead of bytes: the manifest is not written before the bytes are stored.
3. `incomingFates` / `incoming_fate`: the follow `put` decision (keep, apply, lost-apply, merge-or-hold) is one shared function in tiers, called by `follow::put` and the TS materialise. A no-row file that differs from the head is stale only if its bytes are older and known to the store (`event_knows`); unknown bytes are a genuine local edit and are published with base = head (merge or hold when the head moved).
4. `adopt_worktree`: never writes a head-hash row with mtime 0 and no seen time for differing bytes. The only row without a seen time is for an own head whose file is absent (`own_absent`), so the delete is published.
5. `by_others` / `published_by_others` needs history proof (`stored_shas`): a blob staged by a daemon killed before publishing is not content of others. TS: `publishedProvenV1`, `storedShasV1`.
6. Delete guard: a delete is published only if the manifest or the store (`stored_put_paths`) holds a put for the path; the manifest is partial after a restart.
7. Retired origin: an edit made before the retirement was read is published, one made after is never published and survives in lost.

Tier vectors: `unprovenReverts` and `incomingFates` in the tiers fixture, schema cases `UnprovenRevertCase`, `IncomingFateCase`, `ProbationPutCase.base`; tests in Rust, TS and Python.

## Incident timelines

- 06:03 (05:03Z): m03 was retired, g1-server lifted it with a probation, the lift wrote the receive-only marker, the old daemon reset every differing file to the head; m03 republished its edits and receivers refused them as probation breach. Before that, g1-server restarted at 11:02Z the previous day and published 197 stale puts with base = head.
- 12:03: while m03 was retired, local edits were silently overwritten with no lost copy; cause was no-row files judged by mtime and by_others judged by blob existence, fixed by rules 1, 3 and 5.
- 18:52-18:56: m12 published whole-file versions of the tiers files and the TS replica, reverting these pieces (genuine concurrent edit for the TS replica, stale revert for tiers).

## Apply (g1-server writer)

1. Take `claim_add` on the four engine files and the tiers files.
2. From the repo root run `patch -p1 --dry-run < <diff>`, then `patch -p1 < <diff>` (labels carry an `a/` and `b/` prefix). If hunks fail, run in order with `SEMIO_ROOT=<root>`: `reapply-engine.py`, `reapply-ts.py`, `reapply-history.py`, `reapply-known.py`, `reapply-known-ts.py`, `reapply-engine-tests.py`. Run `reapply-tiers.py` for the seven tiers files.
3. Run through the `repo` binary: engine crate tests, tiers crate tests, daemon `update::` tests, and the TS tests `♻️retirement-lift`, `🧓️older-copy`, `🧓️stale-base`, `🧓️stale-ring`, `🚷️retired-puts`, `🛑️retired-restart-flush`, `🧭️rebaseline`, `🏁️race`, `💥️killpoints`, `🪞️echo-revert`, `🕳️absent`, `🪦️deleted-put`, tiers TS.
4. Build and publish the binary, confirm m14, m01 and m12 attest it, delete `.cache/f/boot/resynced.json` on m03, then lift m03 with a probation.
