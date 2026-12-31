# 🧪️ Stage tests on worker Macs, 31 December 2026, 06:10

Marks: **R** read in code or a file, **M** measured in a log or a record of the store, **I** inferred. Nothing was sent, no mark changed, no test run.

Short names: `B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `RE` = `B/🌐️remote-execution`, `CT` = `RE/🚀️offload/🔬️checkout-test`, `FIT` = `../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS`, `FL` = `../FAST-LANDINGS-AND-TESTS`.

## Biggest obstacle

A test on a worker runs **with no sandbox at all**: as the person who owns the Mac, with their home folder, the shared store and their live tree writable (R: `RE/👷️worker/🟦️.ts`, the checkout run goes to `execute(...)` directly, only other actions pass `run.sandbox.wrap`; in the text of `lent-work-…-stage` these are lines 583 and 587). The hub's light line has the kernel fence. A worker verdict can therefore not be OFFICIAL today, and the run is a risk for the person's data.

## 1. Which command takes a stage

| Command | Takes a stage | Choose the machine |
|---|---|---|
| `repo fleet run --on <machine> test-file -- <file>` | **No.** It sends paths only; the worker runs its own checkout. The protocol has an `overlay` field, the command line never fills it (R: `RE/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts` `runFleetRunCliV1`, the call of `runRemoteOperationV1`) | yes |
| `repo stage test <stage folder> --language en -- <file>...` | **Yes**, this is what `stage-test-on-workers` added (R: `B/🚉️land/🎭️stage-run/🟦️.ts` 350, `🛰️fleet/🟦️.ts`) | no |
| `FL/worker-only.sh test <stage> <file>` | yes, `WORKER_ONLY_TRIAL=1 WORKER_ONLY_ORIGIN=<m>`; on hold since 29 December; does not pin the job, so `one-job-past-a-mark.py` would take it for a foreign one (R) | only as a filter |

**Do not start `repo stage test` on the hub while the class is held:** every offer is declined and the files then run on the hub in an overlay, outside the light line (R: `🔌️client/🟦️.ts` `heldBack`, `stageTestV1`).

**How the texts travel** (R: `B/🚉️land/🛰️remote/🟦️.ts` `attempt`, `CT/🔌️client/🟦️.ts`): the request lists path, operation, `base` and `after` checksum of each staged file; the new bytes go to the store as inputs `checkout-test/overlay/<sha256>`; one job per test file.

**How the worker lays them** (R: `B/🚉️land/👷️remote-worker/🟦️.ts`, `🪟️overlay/🟦️.ts` 524 to 565, `B/🚉️land/🔣️.json` `overlay`): a copy-on-write clone of `🧰️framework`, `🌎️hub`, `.storybook` (and of staged top folders) below `~/.l`; `node_modules`, `.cache`, `.nx`, `✏️s`, `.🧬semio` are **links to the worker's live tree**; the staged files are written over it; then `repo test-file --json -- <file>` with the clone as workspace.

**Against which live text:** the worker's own replica, including its unsent edits. It is checked so (R: `CT/🧭️replica/🟦️.ts` 221 to 242, `CT/👷️worker/🟦️.ts` `decide`):
- the worker's journal position covers the hub's at send time (waits 8 s, else `replica-behind`);
- every staged file on the worker's live tree equals its `base`, else `input-differs`. **A stage whose base is not live (built on another stage, or overtaken) is refused.**
- all other files, **the test file too**, are not compared by content.

**Reported** (R: `CT/🧾️text/🟦️.ts`, `CT/🔌️client/🟦️.ts`): the worker checks the laid files, reads them back after the run and answers with one checksum of the staged text; the requester takes no answer with another one. `repo stage test` prints worker, counts, seconds and the first 12 characters. There is no OFFICIAL line.

## 2. Protection, light line on the hub against a worker

| | Hub light line | Worker today | How bad | Smallest cure |
|---|---|---|---|---|
| a. writes | kernel refuses writes to live (but `.cache`), shared store, `~/.l`, content store (`FIT/parallel-stage-test.sh`, `FL/bounded.py`); for a STOP class the whole home folder | none; `SEMIO_MACHINE_STATE_DIRECTORY` is the live `.cache`; `✏️s` and `.🧬semio` lead into the synced tree (R) | **severe**: a test can change files that replicate to all Macs, or `launchd` (the hub lost 14 h on 28 December that way) | code: run the checkout test through the worker's sandbox with the same deny list, plus `launchctl` |
| b. reads live's text of a changed file | kernel ends the reader (`BOUNDED_NO_READ`) | nothing; through a link or an absolute path it passes on live's text | **severe** for correctness | the same sandbox: deny reads of the live tree except `node_modules` and `.cache` |
| c. every loaded file from the copy | `FIT/leaves-the-copy.py`, `[copy] … 0 of them live's` | no check; only workspace packages are bound into the clone (R: `🪟️overlay/🟦️.ts` 157) | high | the read deny of b proves it; else run `leaves-the-copy.py` on the worker |
| d. live moved meanwhile | `FIT/copy-still-live.py` | only the staged files of the clone are read back; live is not looked at. Clone folders are a snapshot, linked ones are not; the clone is not one instant | medium | requester: after the answer, compare bases again and reject if a landing fell between send and answer |
| e. limits | booking 512, then 1024 MB, over it the group is killed; 20 min | placement by need (learned peak, table, else 1536 MB); `repo test-file` books and its warden watches; no kill at the need; time 900 s + 120 s (R: `B/🚉️land/🔣️.json` `remote`) | medium | setting: `budgetSeconds` 300 for eligible files; code: end a job that passes its need |
| e2. priority | `nice -n 19` | the worker does not lower it on a person's Mac (R: live passes no `lower` to the checkout run) | high for the owner | land `lent-work-runs-behind-the-machines-own` (not live, M 06:08) |
| f. leftovers | own process group ended, copy kept on purpose, leases and scratch inside the copy (`FIT/own-leases.py`) | process group killed, clone removed, older ones after 1 h; detached grandchildren survive, leases go to the live table (I) | low to medium | code: leases and scratch in the clone |
| g. secrets in the environment | the session's environment passes, no network fence | the whole environment of the job service, only `SEMIO_REPO_*`, `SEMIO_SEALED_*`, `SEMIO_READY_*` and similar removed (R: `B/🏛️sealed/🟦️.ts` 227); keys below `.cache/f/identity` are left out of the clone but stay reachable in live (R) | high | code: allow-list of variables; deny read of `.cache/f/identity` |

## 3. The class mark

- Rows in `.cache/f/sidecars/build-scheduler.drain.json`. `class.test-file` holds until 5 January 03:49Z: "trial job owed; waits until the hub's store takes writes; opened only on the word of the main session" (M).
- Held: the scheduler declines every job of the class `test-file` at once (R: `RE/🗓️scheduler/🟦️.ts` 294 to 302).
- `open.test-file.<machine>` lets that one machine take the class. It counts only if the machine has no mark of its own and the job is not pinned elsewhere (R: same file 277 to 280). It opens for **every requester**, not only for us. `open.test-file.g1-m16` stands until 15:40Z; g1-m16 itself is marked (disk).
- A marked machine **can** take such a job through `../RAISE…/one-job-past-a-mark.py <m> <log> --class=test-file -- …` (R, not run): it adds the open row for 4 minutes, lifts the machine mark for at most 45 s, waits for a job pinned to the machine, sets both back. In those seconds other requesters' jobs get in too (M: ten in 68 s, its own text).

Obstacles for g1-m17:

| Obstacle | State |
|---|---|
| priority | `lent-work…` not live (M) |
| job service text | g1-m17 runs `328c156c0ba4`, the hub's text differs; m07, m10, m14, m16, m21 ran the hub's at 06:00 (M: `sidecar-code.json`). Cause probably its unsent files (I) |
| 1,545 unsent files | they are in the clone and can change a verdict; "a job's load can lead to a sync restart, which could send old texts over newer ones" (report of 30 December) |
| room at 06:08 | grantable 435 MB (start from 3000), disk 30.7 GiB (start from 30) (M) |
| 45 s window | the job must reach the scheduler in that time; a stage is small, so likely (I) |
| sandbox | none, see 2 |

**Advice: do not take g1-m17 for this.** `--on g1-m21` or g1-m16 are better once they have room (`--on` of the trial script).

## 4. What could go to a worker

A rule a script can apply:

- **Stage:** every base equals live; no `.rs`, `Cargo.toml`, `Cargo.lock`; all paths below `🧰️framework/`, `🌎️hub/`, `.storybook/`; no start code (`CT/🚫️start-code/🔣️.json`, the client refuses it); `stage-reach.py` says `clean`.
- **File:** `.ts .tsx .mts .js .mjs` below those folders; not banned; its text names none of: cluster, container, service or disk image tools (`kind create|k3d|kubectl|docker|startCluster|launchctl|systemctl|hdiutil|diskutil|tmutil`), a sandbox (`sandbox-exec|sandbox_apply|selectRemoteExecutionSandbox`), the store or home (`semio-store|homedir()|process.env.HOME|.cache/semio`), Rust (`"cargo"|"rustc"|repo cargo`); last hub peak at most 1536 MB and 600 s.

**Count (M):** of the last 100 light runs (the `parallel.*` folders of the hub, 01:21 to 06:01) the file rule passes **43** (19 green, 24 red). Refusing reasons, overlapping: Rust 45, store or home 29, own sandbox 20, cluster or service 16, file gone 1. In `light-turns/jobs` (20 finished results): 5. Stage rule alone: 43 of 58 stages with a job (45 have current bases, 6 touch start code, 1 lies outside).

The rule reads the test file only, not its imports, and not the stage rule for the 100 runs (their folders name no stage). So 43 is an upper bound.

## 5. What was tried, 28 to 30 December

| When | What | End |
|---|---|---|
| 27 Dec 21:14 | `remote-stage-trial.ts` | refused twice for room, then no readiness report; `repo stage test` never asked a worker then (R: `FL/findings-2026-12-27.md` 541) |
| 28 Dec | two stage test files on g1-m11 (247 s) and g1-m16 (203 s), green; `stage-test-on-workers` handed over (M: `FL/report-2026-12-28.md`) | three files at once refused |
| 29 Dec 05:21 | a test copy **published its tools** into g1-m16's real store | classes held; this is still the reason on `class.typecheck` and `class.cargo` (M: `FL/worker-tools-2026-12-29.md`) |
| 29 Dec 10:28 to 13:01 | trials with the incident's own job on m21, m16, m07, m10, all green, nothing published; class open on four | clean watched hour; held again from about 21:00 UTC (M: `report-2026-12-30-evening.md` line 31). I found no page saying why |
| 29 Dec | `worker-only.sh` | on hold, too few usable workers (R) |
| 30 Dec 08:06 | trials on g1-m21 | refused for room |
| 30 Dec 11:59 | trial on g1-m18 | `replica-behind` after 8 s; its tool publications not explained (M: `report-2026-12-30.md` 6j) |
| 30 Dec 15:45 to 17:07 | `test-on-m16.py`, class open for g1-m16 only | **worked**: 23 verdicts (22 green, 1 red), median 116 s a file, 109 to 179 s; 3 without verdict (M: `~/.local/share/semio/rce-logs/on-m16`) |
| 30 Dec 18:34 | g1-m16 closed, disk 4.3 GiB | stopped there; the class stayed held for all others |

## The trial (prepared, not run)

`trial-stage-test-on-a-worker.sh`, `--dry-run` by default, `--send` for real, `--on <machine>` (default g1-m17), `--green`/`--red <stage> <file>` if a pair went stale.

| | Stage | File | Known |
|---|---|---|---|
| green | `bundle-3-stage` | `RE/🛰️sidecar/🚦️ready/🧮️plan-funding/🧪️tests/🟦️.ts` | 11/0, 27 s, group peak 153 MB |
| red | `a-foreign-owner-stop-first-stage` | `B/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛑️too-heavy/🟦️.ts` | 6/1, 10 s, group peak 263 MB |

Both runs go to the worker first, each pinned, through `start-when-free.py` and `one-job-past-a-mark.py --class=test-file --disk=30`; then both through `parallel-stage-test.sh`. Compared: passed, counts, failing names. No verdict ends the trial at once.

It refuses unless `lent-work…` is live, the machine's job service runs the hub's text, both stages still carry a change on current bases, and the class is held. Dry run at 06:08 (M): **refuses** (first two conditions). It loads the requester's modules, sends nothing. `a-foreign-owner-stop-first` stands near the front of the landing order, so the red pair will probably go stale first. `--send` needs the coordinating session's word for both marks.

## Proposal for `light-keeper.py`

1. **Fence first** (code, one stage, with a language-agnostic test): checkout tests in the sandbox (writes, reads of live, `launchctl`), allow-listed environment, leases in the clone; no links for `✏️s` and `.🧬semio`. Land `lent-work…` with it.
2. **Trial** with the script on a machine that runs the hub's text and has no unsent work.
3. **Shadow:** the keeper also sends every eligible file to a worker and only records agreement. The hub decides. End after 50 files without a difference.
4. **Route:** eligible files go to workers, the rest to the light line.
   - **Machine** (from the store's records): job service text equals the hub's; no unsent work (never m02, m06, m11, m17, m20, m22); no mark; class open by the coordinating session; attest younger than 30 min, `publishGround` ok, backlog at most 20; pressure normal; disk at least 30 GiB; grantable at least `max(1536, hub peak × 1.15)`.
   - **Limits:** one job of ours per machine, one file per job, 300 s, pinned.
   - **OFFICIAL** (`OFFICIAL yes | worker <m>`): answered checksum equals the stage's; bases equal live at send and at the answer; every file ran with at least one passed case and none failed; no landing in between; the fence was on. Without the fence the line says `WORKER`, never `OFFICIAL`.
   - **Red:** repeated once on the hub before anybody repairs.
   - **Lost job** (no answer, `operation-lost`, fault, refusal): not a result. The file goes back to the hub's line; that machine is left out for this run; two losses in a row, out for one hour.
   - **Result file:** the keeper's `.result` gets one row per file with `where`; `OFFICIAL` only if every row qualifies.
5. **Two or three Macs:** one keeper, one slot per Mac, shortest files first; the files of one run may spread over them; the hub keeps its turns for the rest. At 116 s a file (M, g1-m16) a Mac does about 30 files an hour (I).

## What I could not find out

- What the job service of each Mac holds in its environment (closed on purpose).
- Whether detached processes survive a worker job; whether the warden there would end a test that outgrows its need.
- Why the class was held again on 29 December at about 21:00 UTC.
- Whether "the hub's store takes writes" is met now.
- How long the clone takes on a worker, and whether the 45 s window holds for this requester: not exercised.
- Whether the repair against tool publications from test copies holds for a stage with tool files on today's workers.
