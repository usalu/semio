# 🗃️ Do carried jobs use the shared cache? (31 December 2026, 14:35) Not decided

Found by play-on-the-fleet: after its carried wasm build on g1-m10 (14:24:47) neither of its two crates reached the shared cache. If this holds for all, 74 components would each compile some 540 common crates.

## Measured (published metric rings, `units-in-window.ts`)
| Machine, window | our carried jobs | uploads of content | hits of content |
|---|---|---|---|
| g1-m21, 04:30 to 05:26 | yes | 2,045 | 11,268 |
| g1-m21, 03:00 to 03:59 | yes | 1,357 | 12,892 |
| g1-m21, 06:00 to 07:59, per hour | no | 165 to 227 | 3,510 to 5,014 |
| g1-m17, 02:20 to 03:05 | yes (puzzle, energy) | 288 | 3,960 |
| g1-m17, 08:00 to 08:59 | no | 313 | 4,300 |
| g1-m10, 14:24 to 14:27 | yes (2 crates) | 2 (`.wasm`, log) | 7 |
| g1-m10, 13:38 to 13:41 | yes (2 crates) | 0 | 7 |

- Questions about units on g1-m10 during both jobs: 11 in three minutes, the machine's idle rate (about 230 an hour).
- `build.units.*` is 0 for every carried job, on g1-m21 too. Those counters may read only the machine's own cache root, so that proves nothing.

## Read
- g1-m21 keeps its Rust store in an image; g1-m10 and g1-m17 in a plain folder. There the native front prints "The case-sensitive compiler partition is unavailable on this host" and goes on (`🛟️native-fallback`).
- `🔗️unit-cache/🦀️.rs`, `variables`: when the unit cache answers "off", the native front compiles WITHOUT it and drops the reason (`SEMIO_UNIT_CACHE_REFUSAL` is read nowhere in the Rust front). So such a case would be silent.

## Tried
- The same function called on the hub with a plain folder as cache root: it answers with wrapper, endpoint, read-write. So a plain folder alone does not switch it off.

## Next
- play's second tiny run on g1-m10 prints the ten names of the environment from its build script (no token). Wrapper missing: the cause lies in the launch on that machine. Wrapper there: in the lookup or the upload.
- Whatever the cause: the native front must say when it compiles without the cache. For the native release list.

## 14:36 to 14:40
- The run that should decide (play's source with the ten names) did not reach g1-m10: the hub's load was above 100, the command needed more than 45 s to send its job. Mark off 14:36:41 to 14:37:41, no job got in.
- The hub's store holds 6,795 action entries now, 3,095 of them written after 14:00; none from glTF's window of this morning. What the morning's jobs stored cannot be looked up any more.
- Carried jobs start outside the worker's sandbox (read: `👷️worker/🟦️.ts`, `checkoutRun` goes to `execute` directly). That has nothing to do with the cache question.
- Tried on the hub, scratch folder on a plain volume, no upload: the real wrapper compiled one tiny crate (miss, stored in its own cache root) and restored it the second time (hit). So a plain folder works for the wrapper too.
- The wrapper needs 1.2 s for a hit and 3.5 s for a miss there (hub at a load of 90). On g1-m10 Cargo built both crates in 0.94 s in all. That speaks for "the wrapper did not run there" (inferred).
- The line "The case-sensitive compiler partition is unavailable on this host" stands in the logs of g1-m21 as well (energy-10, puzzle-7), although its store is an image. So the line is no sign of a missing cache, and image or folder is not yet shown to be the reason.

## How long the hub keeps what it gets (14:41, from the cache server's own status)
| | |
|---|---|
| Bound for contents now | 6.44 GB (6.24 GB half a minute before; it follows the free disk) |
| Held now | 1.83 GB, 7,274 entries |
| Written per hour, by its own ledger | 9.24 GB |
| Half of what was dropped was younger than | 94 minutes |
| Aim of the policy | nothing younger than 24 h goes, 48 h wanted; that would need 443 GB |
| Free on the volume, reserve | 37.2 GB, 29.8 GB |

- Read: the bound is `blobSharePercent` (50) of the host store's cap, and the cap is what it holds plus the room above the reserve. So it rises by itself with free disk, by about half of it. With 12 GiB more: about 12 to 13 GB (inferred).
- Size of a unit: 1.5 to 2.2 MB (g1-m17: 5,301 units in 7.86 GB; g1-m21: 1,517 in 3.30 GB and 8,651 in 13.58 GB). 4,000 crates: 6 to 9 GB. Not measured for wasm release.
- So the hub can hold play's crates only if little else is written meanwhile; at 9 GB an hour they are gone after one to one and a half hours.
- **The number to change:** `remoteCache.server.blobSharePercent` in `📚️library/🏗️build/🔣️policy.json`. 80 instead of 50 gives about 10 GB now, 20 GB with 12 GiB more. What the hub's own unit caches hold is taken off first (`fixed` in `remoteCacheBoundV1`). Not tried.
- **Better for play:** each machine has a unit store of its own below its Rust partition, and it stays from job to job although the lane is new. g1-m21 has 84 GiB free. If all components are built on one or two machines, their common crates come from there and the hub's bound matters little. It depends on the same open question: does the wrapper run in a carried job?

## What is written, and is it ever read? (14:43, `what-the-cache-holds.py` and the server's own drop records; almost no load)
Sample of 1,500 of the 7,047 entries held now, 1.68 GB, all of it from g1-m02 (the store began anew after 14:22):

| Kind | Share of bytes | Size each |
|---|---|---|
| `.rlib` | 65 % | 1.84 MB |
| `.rmeta` | 28 % | 0.79 MB |
| one `.wasm` | 4 % | 65 MB |
| libraries (`.dylib`, `.a`) | 1.4 % | 3.9 MB |
| `.d` and tables, programs, rest | 1.6 % | small |

- So there are no test programs and no incremental leftovers in it to speak of. In this sample there is no group that could simply stay out.
- One crate is about 2.6 MB in both files (dev build). 4,000 crates: about 10.5 GB, more than my first figure.

142,371 entries dropped for lack of room since the records begin (last 30 h or so; the file turns over by size):

| Reason | Entries | read at least once before |
|---|---|---|
| over the bound | 72,240 | 53 % |
| their contents were gone already | 70,131 | 28 % |

- By the machine that wrote them, read at least once: g1-m06 60 %, g1-m14 57 %, g1-m21 57 %, g1-m17 56 %, g1-m07 45 %, g1-m02 43 %, g1-m18 31 %, g1-m11 26 %, g1-m10 17 %, g1-m08 16 %, g1-m15 12 %.
- Careful: an entry that is dropped after 94 minutes had little time to be read. "Never read" is therefore too high, and it is no proof that the entry was useless.
- Wanted next: bytes, not entries, per machine and reason. The drop records hold only the size of the entry, not of its contents.

**Where bytes could be saved without losing a hit (idea, not tried):** an `.rlib` carries a copy of its crate's metadata, and the `.rmeta` is stored beside it. Storing it once would save up to about a quarter. Belongs to lean-builds; the key and the restore must know it.

## Does g1-m02 push the others out? (14:44, the server's own count of who read whose units, since 27 December, 10:24)
| Written by | read by itself | read by other machines | share of others | entries dropped for room (last 30 h) |
|---|---|---|---|---|
| g1-m16 | 11,401 | 68,393 | 86 % | 7,213 |
| g1-m20 | 19,843 | 60,678 | 75 % | not in the list |
| g1-m07 | 6,130 | 50,110 | 89 % | 10,076 |
| g1-m17 | 6,194 | 48,650 | 89 % | 13,928 |
| g1-m21 | 11,605 | 47,329 | 80 % | 7,561 |
| **g1-m02** | 12,556 | **44,685** | **78 %** | **19,657** |
| g1-m10 | 5,071 | 31,226 | 86 % | 5,293 |
| g1-m08 | 7,939 | 17,742 | 69 % | 11,497 |

- So over four and a half days g1-m02's units were read by others often, in seventh place. That speaks against "fits nobody".
- But it writes most by far: per dropped entry about 2.3 reads by others, g1-m16 about 9.5, g1-m08 about 1.5. The two columns cover different times, so take that as a hint only.
- It does not answer the question for today, when g1-m02 alone wrote. Snapshot of the count at 14:44: `rce-logs/20261231/consumption-1444.json`; compare after an hour.
- The pair names read producer first, then reader (`🧾️provenance/🟦️.ts:22`).

# Answer (14:49): no carried job uses the unit cache, on any machine; one line cures it

**Measured,** g1-m10, 14:44:59 to 14:45:07, play's source with the ten names: `RUSTC_WRAPPER` is set and empty, all nine cache variables are missing. So nothing is looked up, nothing stored, not even in the machine's own store.

**Cause** (read in the code, link by link; the last link is what was measured):
1. The worker books a job as `fixedMegabytes: <all>, perJobMegabytes: 0` (`🛰️agent/🎟️lease/🟦️.ts:62`).
2. The plan the job hands on names the memory of its jobs: jobs times `perJobMegabytes`, so 0 (`planHostCapacityV1`, `📏️decision/🟦️.ts:1217`).
3. The native Cargo inside takes that plan before the ledger's row (`carried_budget`, `🏃️run/🦀️.rs:211`) and gets 0 MB.
4. With 0 MB it starts no compiler broker (`🛡️scheduler/🦀️.rs`, `prepare`), and only with a broker does it attach the unit cache (`🛤️session/🦀️.rs:829`). No message.

**So g1-m21 was no exception.** Its many uploads and hits last night must have had another source; I took them for our jobs' wrongly. The seven logs of carried jobs I looked at (three on g1-m17, two on g1-m21, two on g1-m10) are alike.
Consequence for the past: every carried check and build of the last days compiled everything anew. glTF: 5 min 34 s, energy: 10 min 53 s, puzzle: 13 min 42 s.

**Cure without a native release:** `a-lent-booking-names-its-memory-stage`, 5d1bb826…, 5 files. The booking becomes `fixedMegabytes: 0, perJobMegabytes: <all>`. The sum is the same, one job as before; the plan now names it. Tests and types not run. Red side: `a-lent-booking-names-its-memory-red-CHECK-ONLY-stage`.

**Doubt:** with the broker running, a compiler that needs more than the booking has to ask for growth, where today it simply runs. Whether that waits, grows or ends in a carried job is not known. So: after the landing first the tiny job, twice (the second must restore), then glTF's editor again, where time and memory without the cache are known.

**It also touches** `cargo build`, `cargo check` and `typecheck` sent by the fleet: they run in the same kind of booking.

# Do the fleet's normal units have the same gap? (read in the code, 14:52 to 14:54, nothing measured)

- **Normal units: no.** A lent unit is one `rustc` call. The worker runs it directly in its sandbox, without Cargo, broker or wrapper (`👷️worker/🟦️.ts:576-579`). The cache is asked by the sender before the unit leaves.
- **Jobs that take the worker's booking with them: four operations** (`reservationOperations`, `🛰️remote-operation/🧬️schema/🔣️.json:291`): `cargo build`, `cargo check`, `cargo carried`, `typecheck`. The first three run Cargo and have the gap; the same line cures them. `typecheck` runs no Cargo of its own as far as I read.
- **Possibly also builds on a Mac itself.** The gap is in the plan, not in the fleet: every holder that books `fixedMegabytes: X, perJobMegabytes: 0` and starts Cargo below its grant hands on 0 MB. Candidates in `🌡️host-capacity/🟦️.ts`: line 178 (`reserveRootCommandCapacityV1`, for example `dev playground`), line 626, line 722 (playground coordinator). Whether Cargo below them takes that plan or books its own grant is NOT checked. The ordinary `repo cargo` door (line 482) is another way and not judged here.
- Check for it: start a build script that prints `RUSTC_WRAPPER` below each of the three holders, as on g1-m10.

# A compiler that needs more than the booking (read, not measured)

- The broker first asks the capacity gate of the machine for more memory (`growth_of`, `🛤️session/🦀️.rs:90`; `🛰️broker/🦀️.rs`, `admit`).
- If it is refused, the answer names the reason, the predicted bytes and the allowed bytes (`refuse`, line 740), and whether asking again can help.
- One exception in the code: with nothing else running, a unit marked serial is let through although it is larger than the allowance (line 652). When that mark is set I have not read.
- To be shown by the proof with a job booked too small on purpose.

## Growth of a lent job (14:54; lean-builds' reading of the broker, and mine of the growth client; nothing measured)

- A compiler predicted above the booking asks for the missing part. Room: it is booked beside the grant. No room: rounds of up to 5 minutes, 8 by policy, then refused. More than the machine may lend: refused, or alone if no larger machine holds it.
- What happens when a compiler exceeds the booking against its prediction is not known.
- **Gap:** the extra part is booked with priority `batch` (`🎫️gate/🌱️growth-client/🦀️.rs:1`; the TypeScript way too, `🌡️host-capacity/🟦️.ts:298`), also when the job itself is `lent`. So lent work asks for its extra memory in the same class as the owner's own builds. Today the same compiler takes that memory without any booking, so the cure does not make it worse; but the extra part should be `lent` like its parent. The client is native, so that needs a release.
- Until then: carried jobs get a booking that covers their largest known compiler, so that they do not have to grow. The proof with a job booked too small runs only on a machine with free memory, with the watcher on.

# Correction of the cure (15:00)

- `a-lent-booking-names-its-memory-stage` (5d1bb826…) is WITHDRAWN: OFFICIAL no at 14:58. The gate accepts a lent booking only with the whole amount as fixed block (`🎫️gate/🟦️.ts:693`). Live, every worker would have refused every lent job. I had read the booking's sums, not this condition.
- New: `a-lent-plan-names-its-booking-stage`, 7fce5f32…, 4 files. The booking and that condition stay as they are. Only the plan handed to the job names the whole amount as the memory of its one job, as the gate already does for a grant it adopts. One line in `tryHoldHostCapacityV1`.
- Tests: plan test, lease, stop-transfer, and three of the gate (warden-hold, grant-record, grant-covers-life). Not run yet at 15:00.
- The local holders named above (`dev playground` and others) take another way (`withHostCapacityV1`) and are not changed by it.

# Proven (15:39): carried jobs use the unit cache

Live since 15:23:34 (`a-lent-plan-names-its-booking`), g1-m10 runs it since 15:30.

| Job, same source twice, g1-m10 | On the worker | Restored from the fleet | Restored from its own cache | Compiled |
|---|---|---|---|---|
| two small native crates with a test, 15:38 | 8.0 s | 5 | 0 | 0 |
| the same, 15:39 | 6.1 s | 0 | 5 | 0 |
| lane repair, 15:41 (red: a function is missing) | 50 s | 2 | 9 | 34 |

Without the cache, for comparison (earlier runs, not the same text as today): glTF 5 min 34 s, energy 10 min 53 s, puzzle 13 min 42 s. glTF runs twice now.

# A unit that needs more than the booking stands still (15:32 to 15:37)

- Growing fails every time: `Admission(Ledger(Kind(InvalidData)))`. The message names the missing amount, the unit then waits for ever.
- What the broker predicts for the final step of a wasm component (`🛰️broker/🦀️.rs:56`, `🛰️broker/🧬️schema/🔣️.json`): 6,144 MB when nothing is known, 3,072 MB when the profile switches LTO off, and 1.15 times the median of the measured ones as soon as three components of the same profile were measured on that machine.
- What was measured (play's list): architect 8,131 MB, note 6,137 MB, brep 3,067 MB. So 6,144 is right in size for the large ones and too much for most.
- What the machines can grant at 15:45: g1-m21 3,463 MB (6,503 available), g1-m17 4,580, g1-m07 4,224, g1-m10 4,656. So a booking of 6,656 MB fits nowhere now.

# glTF's editor with the cache, first run (15:46:17 to 16:00:18, g1-m10): slower than without

| | Time by Cargo | Units compiled | Restored | Stored |
|---|---|---|---|---|
| without the cache, g1-m17, 06:33 (549 crates, older text) | 5 min 34 s | all | 0 | 0 |
| first run with the cache, g1-m10 (602 crates) | 13 min 49 s | 801 | 18 | 795 |

- The counters cover the whole machine, lent units of others in that window included.
- So filling the cache cost about 8 minutes, roughly 0.6 s for each unit. Not separated: the question to the hub (2,414 misses), the upload (5,029 blobs), the broker, and the lent units that ran beside it on the open machine.
- The hub refused 16 requests by timeout.
- The second run with the same source follows.

## How long the hub keeps what it gets, again (18:19 to 18:25), and a correction
| | 14:41 | 18:25 |
|---|---|---|
| Bound for contents | 6.44 GB | 40.3 GB |
| Held | 1.83 GB, 7,274 entries | 11.2 GB, 40,822 entries |
| Written per hour (mean of 24 h, repeats counted) | 9.24 GB | 8.57 GB |
| Growth of what is held | - | about 2.5 GB an hour since 14:41 |
| Dropped for lack of room | the rule | nothing: 5 drops in all since 14:41, none for the bound |
| Median age of the dropped, last 24 h | 94 min | 103 min, but almost all of these drops are older than 14:41 |
| Free disk, reserve | 37.2 / 29.8 GB | 72.8 / 29.8 GB |

- The bound did grow by itself with the free disk. A unit built now stays for the moment.
- How long: at the growth of this afternoon the bound is reached in about 12 hours ((40.3 - 11.2) / 2.5; computed). By the server's own count, which takes every write as new, the room is worth 4 hours. The truth lies between and nearer to the first, as long as many writes are repeats.
- 24 hours by the server's count would need 206 GB, 48 hours 411 GB. By the growth of today 24 hours need about 60 GB.
- **CORRECTION: `blobSharePercent` 80 instead of 50 changes nothing now.** `remoteCacheBoundV1` takes the larger of the share and what the target of 48 hours needs, at most the cap. The need (411 GB) is far above the cap, so the cap itself counts already, less what others hold and the headroom. My line of 14:41 ("80 gives about 10 GB") was wrong. The share matters only once the need falls below the cap.
- What does help: free disk on the hub (each GB free is about a GB of bound), and fewer or smaller writes.
- `repo remote-cache status` fails because of the closed schema in the installed native program (inferred): blocker g1-server-4033. `rce-watch/cache-status.ts` reads the same figures.
- Where the hub's disk went since the afternoon (18:28): shared cache +9.4 GB; source folders of carried jobs 3.1 GB in all (14 folders, the largest `play-whole-folder` 0.83 GB); `old-copies-2026-12-31` 1.4 GB. About 8 GB of the 22 are not explained. 64 GiB were free at 18:28, 69 at 18:19: something else is writing now.
- `.cache/scratch` is not it: 571 folders, 0.13 GB in all by single folders (28 MB by the total of `du`, which counts linked files once); nearly all of their processes are gone. So the 8 GB stay unexplained; candidates not measured: the hub's own compile lanes and image files, copies of the light line.
