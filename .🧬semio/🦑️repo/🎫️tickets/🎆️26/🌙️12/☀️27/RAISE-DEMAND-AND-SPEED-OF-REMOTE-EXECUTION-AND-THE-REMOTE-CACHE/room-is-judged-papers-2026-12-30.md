# 📏️ room-is-judged-at-the-units-size: papers at 23:30, 30 December 2026

Stage `/Users/ueli/.local/share/semio/room-is-judged-at-the-units-size-stage`, 15 files, sum 5dbdd1eabed8cd5aa55ae1e1515b0f6187a4245bb71eb3293cb7b37534470072.

## Passes on this text
- "OFFICIAL yes | room-is-judged-at-the-units-size-stage | 4 files", 21:48: unit-size 9, offer 4, travel-peak 28, drain 19.
- Slot: leaks 13, main unit-cache test 30.
- Reading of the main unit-cache test: its two reds in the first slot run were time limits (240 s and 120 s) on a loaded hub; 30 of 30 pass in the second slot run, whose product text is the present one. It does not load the scheduler file, so it is not owed again after the join.
- Light: fleet restart 5, scenarios 1, fleet 10, sidecar drain 6, cache-hold 3, operation-ride 2.
- Red on live: unit-size 6 of 8. The offer test fails when the peak is recorded only under another profile key.

## Red on the stage and on live with the same words
`🧰️command` 6, native-link 2, signed-fleet 1, cluster 2, sidecar 1, disk 2, `🚀️offload/🧪️tests` 2, `⌨️command` 1.

## Slot comparison on live's text (through 23:4x)
- Probe inside `repo stage test`: `sandbox-exec` exit 71 after 205 ms, "sandbox_apply: Operation not permitted". A test whose worker needs its own sandbox cannot be proven there.
- Red on live with the same words as on the stage: buildscript `☁️offload` 4 (worker refuses without a sandbox; not provable in the slot, refused on live as well), `☁️fleet-store` 1 (the entry and manifest are not stored with a slot in time), `bench/🛰️fleet` 1 ("under forced local pressure": timed out waiting for the worker to report its load).
- `☁️stage-remote` 3: same refusal on the stage, not run again: not provable in the slot.

## Open
- `📮️registry`, `🆔️metadata`, `📸️snapshot-roots`, `🔭️cutoff`, `🔁️churn`: red in an old run, not compared. `ask-again`: red on live by fast-landings.
- About 48 further unit-cache files.
- Join with `hub-executes-nothing-for-others`, then unit-size, drain, offer and the cluster files again; types of the two test files changed last; would-promote.
- After the landing: `prove-units-reach-workers.py`; its two "before" runs shortly before.

## Night run of the wrapper files (STOPPED: load or disk, 04:28)

Table with one line per file: `wrapper-night.tsv` (column `loads scheduler`: owed again after the join).

- Pass on the stage: 0
- Red on stage and live with the same words: 0
- Red on the stage alone or in other words: 4 (`🧪️tests/🆔️metadata`, `🧪️tests/🔭️cutoff`, `🛰️fleet/📮️registry/🧪️tests`, `🧪️tests/📸️snapshot-roots`)
- Need a sandbox of their own (not judged): 0
- No result: 0

## Continued by the new session, 31 December, from 04:23

The stage is unchanged: sum c230bbd1…, all 15 bases equal live at 04:26.

**The ninth job of the fleet test: not explained.** One red run (00:52, "Expected 8, Received 9") kept no counters. Since then FLEET-WHY is OFFICIAL yes, 2 files, 20 of 20 cases, always eight. Read in the code: the counter rises at every hand-over (`🗓️scheduler/🟦️.ts:634`), so a refused or repeated job would count twice; that it was one is not shown. The count of the test stays 8. `the-fleet-test-counts-repeats-stage` (8 plus `retried`) is withdrawn from landing by word of the coordinating session.

**The four red files, stage side** (04:33, exit 1; the live side waits):
| File | Result | Words |
|---|---|---|
| registry | 0 pass, 3 fail | the test calls `sweepSpoolsV1` without its third argument `scope` |
| snapshot-roots | 4 pass, 2 fail | the light line forbids writing to `~/.l` (EPERM) |
| metadata | 3 pass, 1 fail | after a body edit the dependant is compiled, not served |
| cutoff | 4 pass, 1 fail | the same |
`interface-cutoff.md` names cutoff as red on live since 27 December, with its cause.

**Waiting:** 43 further unit-cache files (the 44th, `🎰️jobserver/🧪️tests/🦀️probe`, holds no test), types, would-promote.
**Not judged:** `☁️offload` and `☁️stage-remote`; their workers need a sandbox of their own.

`wrapper-night.py` ran for a moment at 04:28 because it was imported; it stopped at once at a load of 87, started no test and only rewrote the section above.

## Live side of the four red files (04:52) and what decides

- registry: 0 of 3 on both sides with the same words. Not room's.
- snapshot-roots, cutoff, metadata: live side without a result; the strict write lock of `room-LIVE2-CHECK-ONLY` ended them (exit 137).
- cutoff and metadata decide whether room may land. Queued again on live's product text (`room-is-judged-at-the-units-size-red-CHECK-ONLY-stage`, class clean) and, as a counter-test, on `interface-lto-off-HOLD-stage`.
- The write lock is not a likely cause of the misses: in the same run, under the same lock, the second round without an edit found a, b and c in the store (cutoff:66 passed).
- Expected, not measured today: red on live as well. `🔭️interface/🧬️schema/🔣️.json:28` still refuses every unit with an `lto` option, and `📐️canon` gives such units `lto=off`; `interface-cutoff.md` measured cutoff red on live on 27 December. Room changes one line in each of `📜️core.ts` and `📜️script.ts`, the figure declared when a unit is offered to the fleet.
- Types: ended after 5 of 9 parts at 20 minutes, no verdict. In these 5 parts live and stage have the same number of errors. "(1 new)" in the part lines counts files that live does not have, not errors (fast-landings). Room goes into the next joint check with its final text.

## 05:26: the four red files are decided

Run on live's product text (`room-is-judged-at-the-units-size-red-CHECK-ONLY-stage`, 3 files, under the same ordinary write lock as the stage side): cutoff 4 pass 1 fail, metadata 3 pass 1 fail, snapshot-roots 4 pass 2 fail. The same tests as on the stage, with the same words (compared line by line, paths and times left out). registry was already red on both sides. **None of the four comes from room.** snapshot-roots says nothing about the product on either side: the lock refuses `~/.l`.

Open: 43 further files. Finished so far with 4 red: portable, cut-identity, unreadable-source, provenance-equality; their run on live's text waits. Then types and would-promote.
