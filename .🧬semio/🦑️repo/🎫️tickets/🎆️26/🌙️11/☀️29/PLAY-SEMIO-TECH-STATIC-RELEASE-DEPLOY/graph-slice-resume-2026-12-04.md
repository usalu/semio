# Graph slice worker: resume after renegotiation or cut (2026-12-04)

Evidence: `🗑️generated/release-frozen-2026-12-04.log` (3003 lines).

## What the log shows

- Attempt 1 ran the inventory (650 owner checks, 0 restored checkpoints), then `taken 0 of 546` to `owners done 546 of 546` (812 s to 1237 s of the read), then the worker was over its 3944 MB reservation at 4780 MB ("requested a larger reservation", "cut smaller step 2 of 6", "grant 2886 MB").
- The next workers did resume: inventory restored 10, 60, 98, 498 owner checkpoints (`restored owner checkpoints`), and the message itself says "It reuses saved results when validation succeeds". The per-owner project records are persisted as `np/<key>.json` and the take adopts them after a verification.
- What each restart repeats is the verification: 0.7 M, 1.7 M and 2.6 M "verified memo rows" per attempt (every row of every restored owner is probed again), then the take verifies 546 stored records again. Under swap pressure the repeated probing is what takes minutes, and the warden SIGKILLs the worker (lines 1349, 1625, 2580, 2770) before it ever reaches the post-owner phase, so the next attempt starts again at `opening the graph store`.
- Later attempts show `0 restored owner checkpoints` with only `memoized` owners seeded from the admission memo: the owner-vouch ledger could not vouch (see below), so nothing but the checkpoint packs stood between a restart and a full re-probe.

## Root cause 1: completed owner checks are re-probed after every restart of a frozen read

`openOwnerVouchV1` (owner-vouch ledger, `owners.vouched.json`) lets a restarted worker skip the probe of owners an earlier worker verified, but only through the change journal of the checkout (`feedOf()`, `connectChangeJournalV1(projectRoot)`). A snapshot read has a bound `sourceRoot` (the lane): the journal of the live checkout says nothing about the lane, so no exact cursor exists, `vouch` is undefined and every restart probes every row again, although a frozen source cannot have changed.

### Fix

- `immutableJournalFeedV1(identity)` in `🕸️graph/📥️load/🪪️owner-vouch/🟦️.ts`: a `JournalFeedV1` whose cursor is the sha256 of the source identity and which reports no change ever for that cursor and `exact:false` for any other cursor. The ledger therefore belongs to exactly one frozen source, a ledger of another source is refused, rows outside the source root are still probed (the vouch only covers rows below the root), and an owner whose rows differ has another id and is probed alone.
- `🕸️graph/📥️load/🟦️.ts`: when `options.sourceRoot` is bound the vouch is opened on that feed instead of the live journal. The ledger flush cadence (64 owners or 15 s, and on abort) is the existing one, so a worker killed by the warden loses at most 64 owner checks.

### Tests

`🕸️graph/📥️load/🪪️owner-vouch/🧪️tests/🧊️immutable/` : language-agnostic fixture `🔣️.json`, independent Python model `🐍️.py`, test `🟦️.ts` (feed contract; five steps: first worker probes all, restart probes only the outside-root owner, edited owner probed alone, other source probes all, ledger replaced by the other source).

## Not changed: take memo across processes

`createTakenMemoV1` (`📦️project-nodes/♻️taken-memo`) is in-process (256 MB budget): a restarted worker re-takes the 546 owners from the persisted `np/` records and verifies them. A persistent, source-digest-keyed take verdict would remove that verification as well, but it touches the record verification contract (`verifyStoredProjectRecordV1`, farm verdicts, fleet claims) and needs its own design and tests; follow-up. The owner checkpoint (`💾️owner-checkpoint`, 256 ring slots x 32 records) was already resumable and is unchanged.

## Post-owner phase: what it materializes (code reading) and the reductions

Order after `owners done` in `🕸️graph/📥️load/🟦️.ts`: `discoverBuildGraphV1` (`🧭️discovery`: test and policy contributions, project merge, file map, dependency edges, metadata, neutral targets) -> `distinctObservationRowsV1` (Map per kind and path over all 2.6 M rows) -> `sealVerdictV1` -> `JSON.stringify(graph)` + sha256 + `encodeAuthorityObservationsV1` + string concatenation -> `portableInputs` + `readBuildGraphV1` (the expanded second copy of the graph) -> write -> rename.

Findings, in order of weight:
1. `sealVerdictV1` kept the JSON text `[kind,path,fact]` of EVERY observed row (2.6 M rows, paths carry emoji so the strings are two-byte) in per-owner lists until the end, then sorted and joined each list (a third copy). Fixed: rows are grouped by owner as numbers; the text of one owner is built, hashed and released at a time. Output byte-identical (the existing seal-under-churn oracle still applies).
2. The graph expansion (`portableInputs` + `readBuildGraphV1`) ran while the serialized graph string, the authority string (both up to the snapshot limit), the 2.6 M observation rows and the compact graph were alive, and BEFORE anything was written, so a kill during it lost all. Fixed: serialization, size checks, write and rename now run in their own scope (`sealAndPublish`), the observation rows are released, and only then is the graph expanded. The published receipt is the checkpoint of the phase: a restart takes the existing `cachedReceipt` path (receipt-check, read, hash, expand) and repeats neither the owners nor the assembly nor the seal. If the expansion fails, the published pair is removed again, so a bad graph is never left behind.
3. `discoverBuildGraphV1` built `neutral` as a second copy of every project and its targets while `projects`, `contributions` and `primary` stayed alive. Fixed: the targets are neutralised in place (same key order, same JSON) and the contribution arrays are emptied once merged.

Not changed (needs the measurement of the next attempt): `distinctObservationRowsV1` (transient Maps over all rows), the string concatenation `head + encoded + "}"` of the authority text, the in-process taken memo (256 MB budget), and checkpointing the assembly itself (a kill inside `discoverBuildGraphV1` still repeats the take from the stored records; a durable keyed product of the owner round for frozen sources is the follow-up).

### Tests

`🕸️graph/🔁retry/🧪️tests/🧬️seal-digest/` : fixture `🔣️.json` (nested project roots, emoji and BMP-high paths, order reversal, empty read, `__proto__` owner), independent Python model `🐍️.py` (UTF-16 code unit sort, SHA-256), test `🟦️.ts`.

## Result

- Owner-vouch test and fixture, shared-ledger, inventory, discovery-round, slice-memory: 5 files passed (repo test-file, snapshot sha256:37a7897e1dfe), 0 failed.
- New immutable-vouch test: 2 pass, 0 fail.
- Stage `/private/tmp/claude-501/stg1` (load, owner-vouch, retry, discovery, two new test dirs): see the final line below.
