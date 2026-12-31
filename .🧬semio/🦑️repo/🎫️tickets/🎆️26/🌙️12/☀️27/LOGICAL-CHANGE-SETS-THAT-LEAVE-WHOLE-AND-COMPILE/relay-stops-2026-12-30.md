# Why the hub's relay is stopped (30 December 2026, 18:36)

Source: `~/Library/Caches/semio/host-capacity/warden/alarms.jsonl`, 75 rows that name the relay, 29 December 01:28 to 30 December 16:22 (measured).

| Reason | Rows | Size when stopped |
|---|---|---|
| `unadmitted`: no booking, memory of the hub short | 72 | mostly 260 to 460 MB, a few 510 to 2,268 MB |
| `danger`: hub in danger | 2 | 167 and 177 MB |
| `cap`: over 4,096 MB | 1 (30 Dec 16:22:28) | 4,295 MB |

- **Two faults, not one.** The missing booking stops a small relay again and again. The cap was reached once.
- **The cap:** the archive build ran 15:04 to 16:22 (coordinator's day, 16:50) in the relay's own process. Inferred, not proven: the build made it grow.
- **Against a part of the build:** the present relay (since 16:22:32) has folded the store and written the pack of reachable objects (6.3 GB, by git) and stands at 152 MB. It then refused for lack of space (needs 23.0 GiB beside a reserve of 29.8, free 42.2). So what grows would have to be the copy into the archive or the hash over it, which this relay has not reached.

Open: which step grows, what a stopped relay costs the other machines, the two repairs.

## Result (30 December, 20:05)

### 1. Does the archive build make the relay grow?

**Yes.** Production evidence (measured): pid 54620 went 590 → 1,527 → 2,174 → 2,268 MB within 42 s of its start (01:12:53 to 01:13:35), when the present relay builds at once; 4,295 MB at the end of the 16:22 build.

Scaled run on made-up files in a scratch folder (under 2 GB, scratch paths checked by the script), footprint as the warden counts it:

| Run | Entries | Content | Writer peak |
|---|---|---|---|
| real writer | 8,018 | 0.28 GB | 62 MB at the end |
| real writer, no git history | 280 | 0.67 GB | under 50 MB footprint (142 MB resident) |
| the writer's own data steps on the real manifest table, made-up paths | 1,360,000 | none | 1,806 MB |

- **Growth is per entry, not per GB.** Fold table 537 MB, entry objects and arrays 481 MB more, sidecar lines and their join 791 MB more, at the very end of a build. About 1.3 KB per entry. Copy and hash did not grow (measured up to 0.67 GB; taken as flat for 24.7 GB, not measured there).
- **`git pack-objects` counts as the relay's memory:** 15 MB at 50,000 objects, 53 MB at 200,000, about 250 B per object. Scaled to 3.17 million objects: about 0.8 GB (not measured).
- **Not explained:** these parts add to about 2.6 GB of the 4.3 GB. The rest (longer real paths, snapshot fold, consolidation in the same process) is not measured.

### 2 and 3. Stage `~/.local/share/semio/relay-books-and-archive-is-bounded-stage` (HELD, question 2b)

It contains the night stage (its 12 files, live's text unchanged since) and:

- The relay holds a lasting-service grant of 768 MB (`interactive-service`, as other resident programs). No room: it runs at once and waits in the queue, which the warden does not count as unadmitted.
- Each archive build books 3,072 MB on its own and waits for room. No number of the guard changed, but a booked process is no longer held to 4,096 MB (section 6).
- **A second fault, found on the way:** the night stage starts the build with the full path of the replica script. The warden never looks at such a command line, so its memory would still count as the relay's. The build is now started as `./📜️script.ts` from its folder.
- The sidecar is written 500 lines at a time, the writer holds paths instead of entry objects: peak of the data steps 1,806 → 1,249 MB (measured at 1.36 million entries).
- New tests: `🔁️replica/🎟️booking/🧪️tests` (JSON cases, Python model), `🥾️bootstrap/🧪️tests/🧾️sidecar.test.ts` (Python `tarfile`).

**Every file of the stage lies in the sync program's folder** (`🤝️shared-worktree`); its `🟦️.ts` files and what they import are in its code digest. The two provision scripts and the README are in the folder, not in the digest.

### 4. What a stopped relay costs the other machines

Duties of the process (`⌨️command/🟦️.ts`): copy the origins of peer groups g2 to g5 into the hub's store, consolidate the hub's git packs, build the join archive, keep the kit, rotate the service logs.

- **File sync between the 21 machines: nothing.** All 22 origins in the store are g1; the g2 to g5 stores are not reachable, so there is nothing to copy. Publishing and applying belong to the replica service. Journals 00:52 to 01:15: the hub and three machines went on publishing.
- **Length of a stop:** launchd starts it again after about 5 s (`ThrottleInterval`); the alarms show new processes stopped again after 11 to 130 s.
- **Waiting:** a joining machine has no archive (none exists; refused for space since 16:22). The kit in the store is of 11 December; its refresh fails with its own errors (`code-changed-while-copying`, `ENOENT`), with or without stops. Git consolidation and log rotation on the hub pause.

### 5. Test runs (state 20:30, paused on the coordinator's word: the hub's sync was ended twice by its watchdog, 20:19 and 20:23)

| Run | Result |
|---|---|
| Light mirror, the 5 files (`parallel-stage-test.sh`, `PARALLEL=1`) | exit 137, `OFFICIAL no, landing: STOP worktree 11`. Passed: sidecar 1/1, room 4/4, nightly 8/8, bootstrap 28/28 |
| `🎟️booking/🧪️tests/🟦️.ts` in that run | killed for writing to the home folder; one case red before that: the made-up command lines did not match the warden's roots (fault of the fixture, repaired in the stage) |
| The same file, repaired, once more before the pause: live write-locked, scratch `HOME`, not an official run | 7 pass, 0 fail, exit 0 |

- **The booking file belongs to the slot:** the capacity gate writes the session ledger under `~/Library/Caches/semio/agent-sessions`. Log of the killed run: `/var/folders/pm/zdg449hs6r33w_2gtsn23byc0000gn/T/parallel.CxSb1s/2bb5dafac213.log`.
- The light run also says: a loaded file is live's, and 12 loaded files (none of the stage's) changed on live meanwhile.
- **Not run:** the official slot run of the booking file, red on live (`tests-only.py`), the type check (queued at place 4, withdrawn for the pause).
- `bases` of all 19 files of the stage equal live at 20:30.
- After the pause: `python3 -I tests-only.py relay-books-and-archive-is-bounded-stage`, then the script on the stage it lays; `repo stage typecheck` and the booking file in the slot.

### 6. The booking alone: `~/.local/share/semio/relay-books-alone-stage` (HELD)

7 files, on live's text: the relay books 768 MB and starts even without room; the archive build is untouched. It lands first; the larger stage names it in `after` and takes its texts as `bases` of the 7 shared files. Nothing run; the wiring in `⌨️command/🟦️.ts` has no test of its own.

**What it ends:** the 72 stops `unadmitted`. A relay with a grant, or waiting for one in the queue, is not unadmitted (`unadmittedWardenRootsV1`).

**Does 768 MB fit?** For the relay at rest, yes: 64 of the 72 rows are at most 590 MB. For a build, no: 8 rows show 1,225 to 2,268 MB.

**Above the booking, by the source** (`🛡️warden/🟦️.ts`):

- Over the grant by 512 MB or more (from about 1,280 MB; lower while the gate charges the small relay less than 768), on a host that is not wholly roomy: the guard marks it and raises its level to `guard`. It does not stop it there: a `script` can only be cancelled, and `guard` cancels no granted one for this.
- At `danger` with severe shortage it may be cancelled, early in the order (above its grant, by the largest excess). Its protection as a resident service ends above 768 MB. So a stop during a build remains possible, reason `danger`.
- Before the grant is given (waiting in the queue) the old limit of 4,096 MB holds.

**The cap stop (4,295 MB) would not recur, and not because the build got smaller.** `capOf` gives a process with a grant 60 % of physical memory instead of the 4,096 MB of its kind: **19,660 MB on this hub**. So the booking, by the guard's own rule, lets the relay grow far past the old cap during a build. The same holds for the build of the larger stage, booked at 3,072 MB: it is held to 19,660 MB, not 4,096. This needs the user's decision before either lands, since no guard was to be loosened.

### 7. The limit stays: each booked program watches itself (both stages, NOT RUN)

Section 6 is why. No field of a grant states a lower limit (`Grant` has none), so the guard cannot be told. It would have to read one, for example `limitMegabytes` on the grant, in `readHostWardenGrantsV1`, and take it into `capOf`. The guard is unchanged.

Instead, in `🔁️replica/🎟️booking/🟦️.ts`: every 2 s the program reads its own tree as the guard measures it and asks `decideHostWardenV1` what it would do with a script **without** a grant and the cap 4,096 less 256. On `cancel`, `cap` it writes the reason in English and German, ends its work (exit 1, launchd starts it again) and ends itself after 30 s if the work does not stop. Relay and archive build each have `limitMegabytes` 4,096 in `🔣️.json`; in the larger stage the relay does not count the build child.

Tests (**not run, not type-checked**): 767 MB not touched, 4,097 MB ended, by the guard's decision function, with a Python model; and that the guard alone leaves a booked 4,097 MB process.

**Weaker than the guard:** the program looks only while it yields. During one long calculation (the sort of 1.36 million paths) it sees nothing, and there the guard now stops it only at 19,660 MB.
