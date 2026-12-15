# LIFT4: lift after flight 81 (14 Dec 2026, 09:26 to 09:35)

## Done
- Preconditions: flight-81 daemon digest ba416320210c (bootstrap/code dir created 09:21) attests on server, m01, m03, m08, m12, m14, m15 (attest age under 10 s at 09:26). No FLY81 post-landing report was in coordination.md yet; the attest digest was the criterion.
- m03: already NOT retired since 06:29:15 (`lift` row in retired.audit.jsonl, code 4c444dd8, by g1-server; not mine). audit-puts since 06:29: 430 puts, 249 fast-forward, 178 new path, 2 STALE BASE, both at 06:30:12 (backlog publish seconds after that lift: `🔏️authorizers/🟦️.ts` base 27b8b533 vs head 14d6951e; `🧭️selection/🧪️tests/🟦️.ts` base 1cd80478 is its own older put). None since, so no new stale put. I did not touch m03 (no probation/arm: it is fully lifted).
- m12 (all lift-check conditions met, disk level soft): probation 09:26:56 via `sw-retire.ts g1-m12 probation`, lift-watch running. Drained and rebaselined (356k rows) by 09:31. At 09:31:28 the server daemon retired it again (by g1-server, reason `probation: a put of .../host-capacity/🎫️gate/🚪️selection/🦀️.rs differs from the head`), held after 5 min, not 30.
- m15 (sync false, apply 763/771, 8 incoming), m14 (sync false, 2 incoming blob-missing heads): not lifted, lift-check not met.

## Finding: rule gap, not a stale put (m12)
12 puts of m12 (hlc 09:30:53 to 09:31:01) were refused as one batch (`.cache/f/held-stale.jsonl`, reason probation, wallMs 1797237062448). Example `selection/🦀️.rs`: put 503bb323, base d4b0e48e. The journal head of the path is m13's put d4b0e48e (Dec 12 05:11), so by journal the put is a fast-forward and audit-puts counts 10 of the 12 as fast-forward (1 no head, 1 real differing base: `🌳️Tree/📏️row-alignment/🟦️.tsx` base 53cfef6d vs head aa9dcfe8).
But the receiver head is its manifest, not the journal: the server file has sha f73d0997 (mtime Dec 12 00:31), and held-stale.jsonl holds m13's d4b0e48e put as held (origin m13 is retired, head f73d0997). So the receivers never applied the journal-head put of a retired origin; m12 got that content (rebaseline from journal) and edited on top, so its base is a head the receivers do not have. Rule gap: probation compares base to the receiver manifest head, while journal-based detectors (audit-puts.py, lift-watch.py) and the worker see the journal head. Detector missed the breach by design (it reported nothing; the server retired it).
Consequence: any worker whose tree contains content of puts held from retired origins (m13 etc., 135,762 held rows) and then edits those paths will breach probation. Likely hits m15 and m14 as well.
Suggested fix (needs a flight): either the worker's rebaseline must restore the receiver head (not journal head) for paths whose journal-head put is held by the receivers, or the receiver treats base == the held put's sha (a base that it holds as held for this path) as a fast-forward over its own head. Not done by me.

## Audit rows
`origins/g1-m12/retired.audit.jsonl`: `probation` (09:26:54, code 72fa3d68, TS tool) and `retire` (09:31:03, by g1-server, code 3ed23227). `lift` row exists for m03 (06:29). `arm`: not exercised (arming needs a retired worker with a non-probation reason or force; no worker passed probation).

## m08
After the flight-81 restart the seed now makes progress: activity done 36864 of 1,100,000 at 09:23:15 (was 0 for 2.4 h before SED). But progress stopped at 09:23:15 (still 36864 at 09:32), attest files 901359, 13558 incoming, sync false, lift-check missing boot (39 < 42), findings failures and publishCode < 2. Not liftable.

## State at 09:35
m03 lifted (not mine). m12 retired again (hold, evidence above). m15, m14, m08 retired, not synced. Watch scratch in 🗑️generated/lift4 (watch-m12.log).

## Not done
m15 and m14 lifts, 30 minute probation hold, arm. They need sync first, and the rule gap above would likely retire them again.

## Addendum 09:40: lift-check disk reading fixed (coordinator request)
Cause: not a field rename. The gate status still carries `diskFreeBytes` and now `disk.freeBytes`, `disk.floorBytes` (24 GiB), `disk.volumeBytes`; the script hard-coded `disk=??` whenever free >= peak + margin (growth of images unreadable). Fix in `lift-check.py` (backup `lift-check.py.bak0935`): read `disk.freeBytes` (fallback `diskFreeBytes`) and `disk.floorBytes`; `disk=ok` when free >= peak + margin and free >= floor, `--` below either, `??` only when the status has no floor. Verified at 09:39: m14 and m15 `disk=ok`; m12 `disk=--` (23.0 GiB < gate floor 24.0, warden soft), so m12 is not re-liftable until it has 24 GiB free; m08 `--` (no file count).
m14: lifted via probation 09:34:50 (sync true, 120/120, queue 0), then rebaselining (356k rows, sync false), lift-watch running (watch-m14.log).

## Addendum 09:45: m12 disk (coordinator request: free well above the 24 GiB floor, at least 40 GiB)
Ran the mesh gate verbs on m12 (`mesh.mjs call g1-m12 reap`, then `collect`). reap: nothing to signal or end (no dead runs). collect: freed 41,893,888 bytes (40 MiB: run-logs 3.2 MiB / 618 files, entry-code 35.3 MiB / 2665 files, rebuildable-caches and build-views 0), free 24,788,582,400 to 24,830,476,288 bytes (23.1 to 23.1 GiB), `reached` false (floor 24 GiB). Target 40 GiB NOT reached; no second pass helps because the gate refuses the rest by policy:
- build-images 43.4 GiB (12 images before, 9 now): blocked `above-image-floor` (gate retires images only while free < the policy `imageFloorBytes`; free 23 GiB is above it).
- worktree-cache 55.5 GiB (partial census, 145,905 files), user-cache 5.9 GiB, replica-state 2.6 GiB, worktree-source 1.0 GiB, user-data 1.0 GiB: `census-only` (the gate never deletes them).
So within the permitted verbs m12 cannot get above 24 GiB. Options for a person or a DSK flight: raise `imageFloorBytes` above the gate floor (so images are retired when free is below floor) or add a collect tier for worktree-cache (m12's own agent cargo and build output, 55 GiB). Nothing was deleted by me outside the gate verbs.

## Addendum 09:42: m14 probation refusal (evidence for HLD)
m14 lifted via probation 09:34:50, rebaselined (356,245 rows, refresh-fold), and at 09:38:36 the server daemon refused 2 of its puts (held-stale.jsonl wallMs 1797237516597, reason probation) and retired it again at 09:38:38 (`retire` row by g1-server). Same class as m12, not stale:
- `.../plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.toml`: base c70f147a; journal has no head for the path; held-stale.jsonl holds 1 held put with sha c70f147a (a retired origin's put the receivers never applied).
- `.../📸️snapshot/🧱️module-cut/🧪️tests/🟦️.ts`: base 784eb95f; journal head is m03 put 52e4ff1a (Dec 11 09:10); held-stale.jsonl holds 1 held put with sha 784eb95f.
Both bases are contents the receivers hold as held (never applied) puts, which the worker got from the journal during rebaseline. Only 2 puts in 4 minutes (m12 had 12), and the first agent edit after the rebaseline breached. Both lifts of this wave (m12 09:31, m14 09:38) retired within 1 to 5 minutes after their rebaseline finished. Lifting more workers now only repeats this; wait for HLD.

## Addendum 09:50: m15 probation refusal (evidence for HLD)
m15 lifted via probation 09:39:59 (all lift-check conditions ok, disk ok), rebaselined (356,248 rows, snapshot-copy), and at 09:42:40 put `.../📦️project-nodes/🏊️project-farm/🧪️tests/🔱️warm-jobs/🟦️.ts` (sha 001c9ddc, base d6cdd45d). The only retiring receiver row is by g1-m14 at 09:43:02 (code 3ed23227, `retire`); the server did not retire it. The journal holds no earlier event on that path, so m15's base d6cdd45d is a content no origin ever published: its tree has the file from the rebaseline snapshot (journal heads of held puts), and m14's receiver manifest has a different head or none. The held log is on m14 (not readable from here), so the exact receiver head is not proven; the pattern (first agent edit after the rebaseline, 3 minutes after the lift, base not equal to the receiver head) matches m12 and m14. Third probation breach of this wave from the same class. All of m12, m14, m15 retired; no further lifts until HLD.
