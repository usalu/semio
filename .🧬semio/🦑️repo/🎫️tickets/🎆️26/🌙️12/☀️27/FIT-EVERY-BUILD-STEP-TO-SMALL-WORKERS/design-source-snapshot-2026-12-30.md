# Why the source snapshot took 730 s for a check of 37 s

30 December 2026. Read-only. "Measured" is from logs and files of the hub; "read" is from the code; "inferred" is marked.

## Answer

- The 695 s in the churn line is **not waiting**. It is the time since the capture began (`seconds: now - began`). The capture pauses 250 ms per round, at most 4 rounds (read).
- The time went into **rebuilding the whole persistent snapshot**: round 1 had 224,752 files to do (measured, first churn line, 648 s), round 2 had 2 (695 s), round 3 none. The change log of the base says `{"g":1172,"full":true}` (measured).
- A full rebuild happens when the state of the base says `updating` (read: `⏩️advance/🟦️.ts`). The capture then writes an empty manifest, deletes the base folder and takes every file again. An interrupted **full** verification leaves no backup to recover from, so it causes exactly this for the next command. That such an interruption happened before 15:23 is **inferred**.
- **Way (a), waiting only for the files the command reads, would gain under a second. I did not build it.**

## 1. Who takes it, how often, what is read

By the policy (`📸️snapshot/🔣️.json`): `typecheck`, `test-file`, `test`, `cargo` run frozen; `run`, `run-many` only report a digest. Stage runs and runs inside an overlay do not capture.

Hub today, from `.cache/f/runs` (measured): 99 `test-file`, 58 `stage test`, 23 `typecheck`, 8 `stage typecheck`. Only 3 runs began a capture (2 `typecheck`: 729.5 s and 79.6 s; 1 `test-file`: 798 s). Since 16 December the ledger `voids.jsonl` holds 451 `test-file`, 97 `typecheck`, 3 `cargo` snapshot runs. Workers: not counted, no run records of theirs on the hub that I found.

The snapshot holds 224,754 files. What a run really read (ledger, median / 90 %): `typecheck` 3,724 / 4,265; `test-file` 692 / 204,797 (50 of 451 read more than 100,000); `cargo` 212,532.

## 2. Where the 730 s went

| Phase | Time | Source |
| --- | --- | --- |
| Round 1 of the base: every file taken again | about 648 s | measured (churn line); 519 s of system time in `time -l` fits file copies |
| Round 2: 2 files | about 47 s | measured difference; it also writes 224,752 entries |
| Round 3 and the lane refresh (1,140 copied, 6 removed) | about 35 s | measured difference |

The two churning files: the first is `🧰️framework/🔨️modules/🎠️kernel/🖼️ui/🦀️.rs` (changed again at 15:33, so somebody was editing it); the second is not named in the log, and who writes them cannot be told from it. A file that still changes is kept at its last complete reading and recorded; nothing waits.

The second run, 14 minutes later, took 79.6 s with 2 files copied (measured). Its phases are **not measured**: a manifest of 64 MB (224,754 entries) is read, rewritten and compared for the base and again for the lane; reading it alone took 4.9 s and writing it 0.9 s on the loaded hub (measured).

## 3. The ways

`📸️snapshot/🟦️.ts`, `⏩️advance/🟦️.ts`, `🔣️.json`, the texts and `🧊️frozen/🟦️.ts` are all in the sync digest (measured); `🔣️.json` and the frozen folder's JSON are built into the native program.

| Way | Change | Gain | Danger |
| --- | --- | --- | --- |
| (a) wait only for read files | small | under 1 s: there is no waiting | none worth taking |
| (b) snapshot only the closure of the named files | large: walk, configurations, dependency links, a lane per closure | the whole first capture for named commands | a folder listing or `existsSync` outside the closure answers "not there" silently: a different verdict |
| (c) keep the last snapshot, bring up what changed | **exists** (journal and file events) | none new | it fails to be cheap in two cases, below |
| (c1) keep the old manifest through a full verification, so that an interrupted one is recovered | small, `⏩️advance` and its test | the 650 s case | recovery must verify, not trust |
| (d) `typecheck` only: run on the live tree, record the files read, compare them afterwards, void on any change | medium; the comparison exists (`🧊️frozen`, ledger "valid/void") | no copy and no capture: 80 to 730 s per run | listed folders must be compared too; a busy file voids the run |

Recommendation: **(c1) first**, then decide (d). Also correct the churn line: say "elapsed", and after round 1 it counts files still to verify, not files that "kept changing".

## 4. What stays true for everything a command reads

The snapshot protects because the command sees one tree. (a) keeps that only if the read set is known before the capture, which it is not for computed paths, JSON and listed folders. (b) would be loud for a missing file read directly, but silent for listings and existence probes, so it cannot be trusted. (d) needs no knowledge in advance: it records what was read, and a change of any of it voids the run loudly.

## 5. The 1.15 to 1.36 GB beside a booking of 768 MB

`time -l` reports the largest child. The checkers were booked 512 MB and checked 1 and 15 files, so it is most likely the process that captures (**inferred**): parsing the manifest and writing it once took 27 to 586 MB resident in a script of my own (measured), and a capture holds the entries, the graph rows and a second manifest beside that. To settle it, one run with the profile marks and the memory per phase.
