# Stale publishes and the base rule

Read-only analysis of the store journal, the store blobs, HEAD and the code (22 Dec).

## The rule already exists
`publishBaseVerdictV1` / `publish_base_verdict` (tiers), wired into both publish paths, first committed in `d9a463a0f42` (21 Dec 00:17): base equal to the applied head publishes, an older or unknown base merges when clean and is held otherwise, an earlier version over a head that is not the base is `old-file`.

The base it judges is **the register row of the publisher** (what this machine last applied), read at publish time. It is not what the content was made from: a tool that writes a whole file from its own older copy leaves the register on the head.

## 19 December 11:54 (1,890 tracked files with that mtime)
- Nothing was published in those minutes: one of these files has a journal event on 19 Dec. All have birth time = mtime and hold exactly the newest journal content of their path: this Mac **materialised** the fleet head.
- The old content entered the journal on **17 December**: 1,407 of the files have their newest event from `g1-m16` at 18h, others from `g1-m17`, `g1-m07` and earlier. The rule did not exist then.

| File | Event | Recorded base | Content |
| --- | --- | --- | --- |
| red squirrel catalogue | 12-17 18:47 `g1-m16` (set 186) | `0d98`, older than the head `d3aa` | version of 12-15 |
| `sweep-views-history.ts` | 12-17 18:03 `g1-m16` (set 40) | the head | version of 12-15 |
| draw viewer canvas test | 12-17 12:36 `g1-m17` (set 41) | the head | the version before the head |

With today's rule only the first is stopped. The other two have base = head and a new stamp, which the rule reads as a deliberate revert.

## 22 December 05:45 (`g1-server`, 454 puts in 15 s)
- Base = head in every put that had a head (356), 98 new paths. The rule answers `publish`, rightly by its inputs.
- The contents are **new** (one is an earlier version), so no version comparison sees them.
- HEAD (03:05) holds the worker status of `g1-m03` (20 Dec) and `g1-m12` (21 Dec): the archivist's tree had those versions before the burst wrote over them.
- Lines the head had added over its previous version and the new content still holds: worker status `linux` 1 of 23, `lifecycle.test.ts` 0 of 8. Over the burst, by puts whose head is another machine's and added at least 3 lines: 66 keep 80 % or more, 4 keep 50 to 80 %, **9 keep less than half** (the files judged unclear). 128 could not be judged (binary, large, no earlier version).

## Answer to the hypothesis
Confirmed in meaning: the base comes from the replica's state at publish time, not from the edit. No disk read is involved, so there is no edit-time base to record; it can only be inferred from the content.

Also found by reading, not reproduced: the Rust publish path sets the register row to the head before the disk holds it (held and kept files are queued for restore). An edit saved in that window carries the head as base.

## Patch 10 (`stale-base.patch`, applies after patches 1 to 8)
Base = head in both bursts, so the content decides (`takeBackBaseV1` / `take_back_base`): a put on the applied head of another machine takes work back when its bytes are an earlier version of the path, or hold less than half of at least 3 lines the head added.

1. **Every such put is noticed**, from one file on. The content it would replace is kept under `lost/<hlc of the head>/`, and it is shown (journal event, status; English and German).
2. **The number only chooses the reaction** (`takeBackRoundV1` / `take_back_round`, `TakeBackPolicy.holdPaths` = 5): below 5 per round nothing is held by this rule and the older rules decide (for earlier versions brought back together the burst rule already refuses from a few files on and restores the head); from 5 on **the whole round is held**, untouched files and deletes with it.
3. **Release:** `repo replica rounds release <id>`, by a person or an agent. The round then publishes, past the older holds of copied-back content too, and everything it replaces is kept under `lost/`. A held round also ends by itself when none of its take-back files still has the held bytes.
4. **Records:** `.cache/f/gates/rounds/<id>.json` (survives a restart); the list for status and dashboard is `.cache/f/rounds-held.json` `{version:1,rounds:[{id,sinceMs,pathCount,paths[<=20],origin,command}]}`, absent when nothing is held.
5. **Unknown base never publishes over a head of another origin** (both twins). Over the machine's own head it publishes: nothing of another machine can be lost there, and holding it stopped a machine's own successive edits.

The lines are counted against the whole hash of the previous version (the journal index keeps it now, `previousContentsV1`); with the short hashes of the ring the 22 Dec case was not detected.

Cases: `takeBacks` (9) and `takeBackRounds` (6) vectors, checked by the Python oracle and TypeScript, Rust tests added; 5 replica tests in `publish-base.ts` with both events, the release, and the two counter-cases.

## How often a deliberate restore would be held wrongly
The journal does not record intention, so this is a bound, not a count of mistakes. Counted: puts on another machine's head that bring back an earlier version byte for byte (the half-the-lines rule is not counted, so both figures are lower bounds); a round is taken as puts of one machine less than 5 s apart.

| Day | Rounds with such a put | Held (5 or more) | Files held / passing |
|---|---|---|---|
| 19 Dec | 112 | 15 | 879 / 104 |
| 22 Dec | 30 | 1 | 26 / 36 |

- The one held round of 22 Dec (07:33, `g1-server`) is a real loss (`overwritten-files-audit.md`): held rightly.
- 19 Dec: intent unknown. 13 rounds are `g1-m02`, 2 `g1-server`. The largest (12:19, 646 files, 630 of them test fixtures, over 311 s) and others of mostly fixtures look like generator output that reproduces earlier bytes. **If so, it would be held wrongly**, and one release per round clears it: at worst 15 releases on that day.
- A restore of an old state by hand or by an agent is held from 5 files on, by design. That includes the files restored on this Mac that equal an earlier version: the first round after switching on may be held. Read the list, then release.

## Not covered
- The threshold of 5 per round: a burst split over several publish rounds into fewer than 5 each publishes; its content is still kept and shown.
- A head that is not yet taken in (new machine, long absence) is not judged here; the register-lag and rebaseline guards cover it. Deletes are not judged as taking work back.
- The Rust side is not compiled.

## The five tests that patches 2 and 5 turned red (`earlier-patches-tests.patch`, test files only)

The four in `🧓️stale-base.ts` keep every assertion word for word; only the fixture changes. It made a `.git` whose `HEAD` is a 20 character hash with no objects, which since patch 2 is an unreadable history and holds publication (intended: nothing leaves that cannot be judged). It is now a repository on an unborn branch, where history is readable and empty.

| test | what it protects | why the old setup was wrong | what protects it now | without the guard |
| --- | --- | --- | --- | --- |
| previous fleet version, an hour before its base | the write goes out on the head, and the replaced head is in the conflict ledger with retrievable bytes (no lost work) | broken `HEAD` by accident, not part of the contract | the same assertions | no conflict record (line that pushes the override removed): red |
| new work, an hour before its base | the same | the same | the same assertions | no conflict record (line that pushes the override removed): red |
| new work, forty days before its base | the same | the same | the same assertions | no conflict record (line that pushes the override removed): red |
| a different write after the base publishes | a genuine edit is not held | the same | the same assertion | publication always held: red (with the seven other tests of the file) |
| progress counts the open sets by condition (`🧳️change-sets-fleet.ts`) | the status says what a set waits for or why it is held | strict equality on the old shape; patch 5 added `stalled` | the same four counts plus `stalled:0` | veto ignored: red (and the veto test of the same file) |

Mutations were run on a scratch copy with all patches. Without the rule that the content decides over the old stamp, the two "new work" tests are red and "previous fleet version" stays green (its bytes are published ones); the record mutation turns all three red.

The hold on an unreadable history, which the old fixture ran into by accident, has its own tests: `🧬️replay-history.ts` (`HEAD` = `garbage`) and the three history tests of `⚙️engine/🧪️tests/🦀️.rs`.
