# 🤝️ Handover of `remote-cache-exec`, 31 December 2026, 04:11

For a new chat that takes over this work. State read at 04:10 to 04:12; look again before acting.

## 1. Who and what

- Repo `/Users/ueli/Documents/semio` on the hub `g1-server`: one live tree, replicated to about 21 Macs.
- Main session: "Work fleet productivity optimization", `local_9fd072fb-4b45-4f50-ae26-8b46dfc3bb5c`. It gives the orders. Old chat: `local_a1fd41cb-83f6-48fa-9176-54c9e95b0570`.
- Others: fast-landings `local_91adebda-b0e1-47ff-adf7-d99c47921fb1`, change-sets `local_921a3b03-1634-4a32-b650-9e318885f460`, worker-readiness `local_3d84b3a2-e5d2-477b-9647-18b0f27a17c9`, lean-builds `local_797c06cb-732f-4992-a51a-8e05163f1a8c`.
- **Task:** real jobs run on every worker that may take them, and results come back from the shared cache. Done means: jobs per hour, open slots and cache hit rate before and after in `report-2026-12-30-evening.md`, every stage green and handed over.
- `T` = this ticket folder. `S` = `/Users/ueli/.local/share/semio/` (stages, folders). `R` = `S/rce-logs/20261231/` (logs).

## 2. Running now

| What | State | Mind |
|---|---|---|
| pack JSON's tests on g1-m21 (change-sets) | repeat turned away for memory at 04:11:34 (EXIT 2: no test ran); since 04:11:55 it waits again for 2,200 MB, source already in the store | goes BEFORE the hub check. Only "pack-run-1 EXIT 0" or "EXIT 1" in change-sets' `🗑️generated/worker-m21.out` means ended; three laws are still unproven |
| Smaller hub check (`semio-hub`) | **not running**, taken back at 04:12 at the handover | start it by hand (3.1) after pack JSON has ended; look before that for `one-watched-job.py`, never twice |
| `open-for-units.py g1-m18` (pid 89484) | g1-m18 open for units since 03:19:30, for 24 h | sets the mark back when a limit breaks or it is killed; do not kill it by chance |
| `peak-of-our-jobs.py` | g1-m21 until about 09:26, g1-m17 until about 10:03 | logs `R/peak-m21.log`, `R/peak-m17.log` |
| `memory-of-one-machine.py g1-m21` | until about 04:46 | `R/hub-sweep-memory.log` |
| Two agents of the old chat: room, carried source | waiting in the light line | may end with the old chat, see 4 |

## 3. Next steps, in order

### 3.1 Measured check of `🌎️hub` on g1-m21 (ordered by the main session)

- First try, one call over 4,276 crates: stopped by the limit after 65 s. The job showed up to 4,862 MB alone, the machine lost about 2,500 MB, 24 crates were compiled. Probably Cargo's own plan (inferred).
- Now smaller: `semio-hub` alone, 1,484 crates. Start by hand after pack JSON: `sh "$T/hub-sweep-1.sh" 3ea0e5884705bca3a900a6c32d635030c61fc24ba3c91b38abed9256aa2f99a9`
- Names in `R/hub-crates.txt` (now only `semio-hub`; the 35 names in `R/hub-crates-35.txt`). Log `R/hub-sweep-check.log`; first try `R/hub-sweep-check-1.log`.
- Evaluate: `python3 -I "$T/what-a-check-found.py" R/hub-sweep-check.log S/hub-sweep-1-folder.crates.txt --json=<file>`. It gives checked, broken, hidden, not needed, with file, line and time of the last change. The last editor is still missing (change journal).
- **Send broken crates to change-sets at once**; three causes are known to them already: `OriginalHostConfigurationMutation` not exported (process, cad, sourcing); four canvas pointer names (renderer); table and value model missing in the manifests of sequence-v1 and vcs-v1.
- Then tell the main session: memory, disk, seconds, checked, broken, hidden. Correct the proposal page: its 1.1 h does not hold (32 calls of about 1,000 crates: about 5.7 h by estimate). `split-a-check-into-calls.py <workspace> <size>` calculates portions.
- Tell change-sets when the check has ended; after it come vcs ledger, drawing scene, energy's editor tests, one at a time (allowed by the main session).
- Delete `S/hub-sweep-1-folder` (0.8 GB) when it is no longer needed.

### 3.2 The sweep of broken crates as a stage

- Page: `proposal-a-living-board-of-broken-crates-2026-12-31.md` (approved in outline; **its cost figures and the five calls must be corrected first**). Basis: `why-no-worker-sweeps-the-crates-2026-12-31.md`, `crate-sweep-what-we-know-2026-12-31.md`.
- Order: `fleet broken sweep` runs by itself on g1-m21, a round only when the text has changed and nobody waits, at most three rounds a day; old boards are shown as old, not as a count. g1-m17 stays out. The brake on the role `compile-health` stays (`unfitLoadPerCore` 0); propose to remove that program.
- To build in: check the lock before each round; names at most 64 and 1,024 characters a call; the hub never compiles, with a test; start limit 2,048 MB, not 3,072.
- `compile-health-memory-stage` is ours, never tested, **not to be laid as it is** (it removes the hub's rule, has a type error, old readers drop its records).
- After it: the sandbox of remote actions for `cargo carried --action=test`.

### 3.3 `files read`

- Released; sum `241e4931…`. Three new files are live and on all 15 receiving machines. Schema goes with fast-landings' bundle 2 (planned about 04:10), then the four programs. At 04:10 schema and programs were not live yet.
- Then g1-m03's 42 files, smallest first, one at a time, saved outside live (`S/m03-files`), sums compared, handed to change-sets. Waits for room: 3.5 GiB for a read, 4.28 GiB for taking files in; it had 3.1 at 03:03. Main: "they wait for room there; no further way now". Call and conditions: `m03-large-files-only-there-2026-12-30.md`.

### 3.4 Room

- Stage `room-is-judged-at-the-units-size-stage`, sum `c230bbd1…`, 15 files. **Not ready.** Open: why the fleet test once counted nine jobs instead of eight (two check-only stages wait in the light line); the four cluster files on live; four red files of the night run (registry, metadata, snapshot-roots, cutoff) against live; the rest of the night run; would-promote; two "before" proof runs.
- The count test may be changed only if a declined or repeated job is shown. `☁️offload` and `☁️stage-remote` are to be named "not judged".
- Directly after landing: one unit must really run on a worker and come back; if nobody sends one within 15 minutes, roll back.
- Notes: `room-is-judged-papers-2026-12-30.md`.

## 4. Stages after room (sums at 04:10)

| Stage | Sum | State |
|---|---|---|
| `waiting-questions-are-no-misses` | `5e79d5ad…` | directly after room |
| `an-error-in-sending-is-counted` | `90748b66…` | after room, to be joined onto it |
| `a-build-without-the-cache-says-why` | `07437f85…` | untested. Must also say when only the fleet part is off (g1-m16) and which program removed units waiting for upload (g1-m08) |
| `a-carried-source-is-its-own-root` | `b5b13340…` | green run waits, 16 before it at 04:10 (`S/waitq/light-green.log`); red run by hand after it |
| `one-reading-operation-passes-a-drain-mark` | `e4cc5a74…` | after room and `files read` |
| `a-closed-machine-takes-small-units` | `a0ab2e93…` | remove `placementSparedV1`, then g1-m17 first |
| `one-pack-is-checksummed`, `no-cut-yet-asks-again` | `9b5ef498…`, `3cbfa18a…` | hold native inputs: split them |
| only the files really read in the key | not begun | saves about 4.4 % of units, 8.5 % of time |

Native parts lie in `…-NATIVE-HOLD-stage` folders and wait.

## 5. Done this night

- `a-new-lane-clears-what-it-needs`: live since 02:32:51, proven on g1-m21 by the drawing check and energy's editor.
- Compiled on workers: puzzle 2D with the glTF repair (exit 0), drawing scene, energy's editor. Five system crates on g1-m17, 04:08: exit 1, one broken crate, `semio-os-store-one-item-operation-wire` (`🧳️receiving/pack-value.rs:181`, E0432), hides 4. By change-sets: test code only, the feature `testkit` was missing; mended in their `one-item-testkit-stage`. The repeat of three crates (`os-9`) is allowed on g1-m17, source sent beforehand.
- pack JSON's first run: 74 pass, 3 unproven for want of a fixture.
- Live again: `🌎️hub/Cargo.lock` (03:40:29), energy's editor (03:26:30).
- Interface key calculated: not worth it (`why-a-unit-seldom-serves-another-machine-2026-12-31.md`). g1-m16 and g1-m08: `m16-without-cache-and-m08-lost-uploads-2026-12-31.md`; their logs cannot be read, nobody goes round that.

## 6. Open questions to the main session

1. May pack JSON start from 2,048 MB instead of 2,200? (Settled if the repeat has gone through.)
2. Is normal priority acceptable for `files read`? It does not run at low priority on the worker. (Not answered.)

## 7. Rules in force

- **Landing:** only the main session lands; finished stages go to fast-landings with sum, papers and what was not run. For would-promote send only the sum.
- Never edit the live tree; work in stages below `S`. No git command that changes anything. No sudo. End only our own processes. Nothing that weakens a check, a sandbox, a sign-in or a memory guard. Never ask the user to run something on another machine.
- The hub compiles nothing for other workers and runs no product build. On live `repo cargo`, `repo test-file`, `repo test`, `repo run`, `repo typecheck` only through `hub-slot.py`; stage tests through `parallel-stage-test.sh`. Rules: `hub-rules-for-everybody.md` in FAST-LANDINGS-AND-TESTS.
- Hub disk: 29 GiB free at 04:10. No new copy or compile below 28, stop at 25. One copy at a time (copy lock), no folder copied in one call.
- Machines: no jobs to g1-m14, m01, m04, m05, m09, m13. Sync on g1-m12 stays off, m19 stays retired. g1-m02, m03, m06, m08, m11, m17, m20, m22 hold unsent work: no restart, reset, resync or clean-up of it. None of our units or images to g1-m03 before it has 12 GiB.
- `holds.json` stays; nobody publishes, approves, seals or installs a native binary, healer or sync program. Docker data on the hub, held deletions and moved code copies stay. Nothing cleans the shared fleet store without the main session's word.
- g1-m17 (marked, sync start 1798222980050): one job at a time through `first-free.py`, from 3,000 MB; the mark is off for 45 s at most; **send the source beforehand** by a call that the mark refuses.
- g1-m21 (no mark): `one-watched-job.py`, one job of ours at a time, 2,048 MB, 20 GiB to start, stop below 12 GiB or when memory leaves calm. A stopped command does not end its job: cancel it as well (`repo remote-execution cancel <id>`; the scripts do).
- Other machines' `.cache` and logs are closed to us on purpose; do not go round it. No question to a machine unless the answer changes a decision.
- Agents: Sonnet or Haiku, three at most. Keep measured, read and inferred apart; "not run" is a result.

## 8. My mistakes, not to be repeated

- Said "ready to land" for a stage that was live for half an hour: look at live before reporting.
- Mixed up two programs (`fleet broken sweep` and `compile-health`).
- Paused a command on a log line that appears only when it submits: three refusals. Prove a repair with a real job before calling it one.
- Read a queue from a field that did not exist, so "nobody waits" was always true: a missing field must stop the start.
- Sent "I have noted it" before the write had succeeded.

## 9. Still owed

`report-2026-12-30-evening.md` holds the "before" figures; the "after" figures are missing (jobs per hour, open slots, hit rate). The ticket is open; close it only when the work is done.
