# ⏲️ Where the build minutes go, 1 January 2027, 00:00 to 13:05

Read from the Macs' published counters, the hub's store and the logs of the carried jobs. Nothing was started on a Mac. Scripts in this folder: `collect-stored-units.py`, `why-two-macs-made-the-same-crate.py`, `what-the-stored-units-cost.py`, `how-much-was-compiled-twice.py`.

**The largest gain is not on the list of mechanisms: builds on g1-m18 compiled about 10,200 units since 06:00 without asking the shared store or filling it.**

## a. From the store, made anew, made twice

A unit is one call of the compiler.

| | Made anew | From the shared store | From the Mac's own store |
|---|---|---|---|
| 00:00 to 06:00, mostly our carried jobs | 14,733 (21 %) | 24,123 (34 %) | 31,332 (45 %) |
| 06:00 to 13:00, people's work | 27,670 (47 %) | 16,499 (28 %) | 15,129 (26 %) |
| the same without g1-m18 | 17,443 (37 %) | 16,379 (35 %) | 13,516 (29 %) |

g1-m01 is missing: it publishes no counters, although it stored units today.

**Made on two Macs.** Counted over the units made today that were still in the store at 13:05: 18,192 units, 762 minutes of compile time.

- **Same crate in the same shape, made before on another Mac: 10,647 units, 387 minutes (51 %).** Most of it was no waste, because the content differed.
- **Exactly the same input: 664 units, 20 minutes (2 %)**, counted over the last 24 hours.

What lies at the bottom of the 387 minutes:

| Cause | Minutes | Can be gained |
|---|---|---|
| another source text in the crate or in one below it | 172 | only by smaller crates, or by Macs that are on the same state |
| not known: the crate below is gone from the store | 176 | not known |
| other features, version or flags, mostly `serde` and `serde_json` | 22 | yes, `root-and-hub-share-their-serde` |
| the snapshot frame in the key | 14 | probably |
| rest | 3 | |

**Limits of these figures.** Of the 14,534 units the Macs counted as stored before 06:00, 3,209 were still there at 13:05, so the night is hardly in the second count. Evicted entries caused at least 31,226 of 468,127 misses today (7 %). The store shrank from 32.9 GB at 06:00 to 14 GB at 11:00, because its limit follows the free disk of the hub.

## The builds that leave the store out

| Mac | Compiled and not stored, 31 December 15:00 to 1 January 13:00 |
|---|---|
| g1-m18 | 13,807, of them 10,260 today since 06:00 |
| g1-m08 | 6,386, of them 323 today |
| g1-m02 | 1,086 |
| all others together | about 1,000 |

- On g1-m18 the store was asked almost nothing in that time, refused 25 requests, and only 4 units were counted as skipped with a reason.
- By the code this fits a build that has no store address, or one with `SEMIO_UNIT_CACHE_REMOTE=off`. Three entries in `.claude/launch.json` set that variable (`raster-react-p6`, `-cut`, `-frozen`). Which of the two it is on g1-m18 is **not known**; its environment cannot be read from here.
- **Size, computed, not measured:** at the average 2.6 s per unit it is some 445 minutes of compile time. If the store had served the same share as elsewhere (48 % of what was not on the Mac itself), about 215 minutes less. Several compilers run at once, so people waited less than that.

## b. Which mechanism gives most per day on a 16 GB Mac

| Mechanism | Today | Minutes per Mac and day | How sure |
|---|---|---|---|
| **Builds that leave the store out** (new) | g1-m18 | about 215 on that one Mac | computed, see above |
| **A stopped job finds its lane again** | 25 stopped jobs, 190 minutes on 4 Macs | at most 48, only on Macs that carry jobs | upper limit: 92 % of the units were kept |
| **Smaller last crates** | 140 units of 60 s and more, 236 minutes | median 12 in such units, 4 of them beyond the first minute; up to 30 on one Mac | measured on the units still in the store |
| **Grants that can grow** | 1 job ended by its limit, 13 minutes | about 3 | counted; the 14 stops by the Mac's memory guard would not be cured by it |
| **The describing tool from the store** | 3 finished components among the units still there | below 1 | counted times 3 minutes |
| **Lanes go with the job** | live since 08:48, no carried job since | not measurable | |

- **By day only two rows help people:** the first and the smaller crates. The others help carried jobs, and none has run since 05:50.
- This was a day without play. On a play night the describing tool and the growing grants count for more (39 and 140 minutes on 31 December, play's count).
- Dearest large crates today, for lean-builds: `semio_plugin_actor_input_wire` 13.4 minutes, `semio_plugin_actor_input_decoder` 12.5, `semio_s_artifact_stdio_txt_tests` 9.9, `semio_s_artifact_stdio_binary_editor` 8.0.

## The two stages

1. **`a-build-says-when-it-leaves-the-store-out-stage`**, 3a468cfe21503c378397e12a59bf22f652a59e1a7f8614868fe3aab12f1e61d2, 8 files.
   - The build prints one line in English and German, and the Mac counts each such unit as skipped, with the reason. It makes the loss visible; it does not switch the store on.
   - Run: the Python model (9 cases) and a parse check. In the light line: 6 test files. **Not run:** those tests, the type check, a real build.
   - Three changed files import a new one (`🙊️unasked`), so its 5 new files must land first and alone.
2. **`a-stopped-job-finds-its-lane-again`**: being written. First question: whether Cargo takes over a lane at all when the source was unpacked anew.

## c. From the wish to the start of a carried job

The last three jobs, all on g1-m10. Start means that `repo cargo` begins.

| Step | `whole-57-components-2`, 05:33 | `whole-61-foldersync`, 05:30 | `whole-60-hub-program`, 05:41 |
|---|---|---|---|
| sending the source | 0 (known digest) | 63 s | 94 s |
| until the command, with waiting | 15 s | 6 s | 121 s, the agent had not taken its new code yet |
| accepted by the Mac | 15 s | 15 s | 20 s |
| reading the source on the Mac | 8 s | 9 s | 11 s |
| **together** | **38 s** | **93 s** | **246 s** |

- **A known digest saves one to one and a half minutes.** That is the step to build next here.
- **Today the wait for a Mac is far longer than all of this:** the row stands since 08:19 and nothing has begun by 13:05, because no Mac that may take the jobs was calm.
