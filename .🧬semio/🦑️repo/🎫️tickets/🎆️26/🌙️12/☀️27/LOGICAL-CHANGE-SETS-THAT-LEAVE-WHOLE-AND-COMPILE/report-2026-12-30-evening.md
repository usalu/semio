# Report, change sets, 30 December 2026, evening

Started 18:10, continues `report-2026-12-30.md`. Kept up to date; numbers with their script, "measured" and "inferred" apart.

## 04:00 Pack JSON's tests run on a worker, and the folders for the release build

**Pack JSON on g1-m21, 03:53 to 03:56: exit 1, 74 green, 3 red.** canonical 2 of 2, laws 72 of 75.

- The reds come from the folder I laid, not from live. `controlled_json_refusal_preserves_real_kind_and_nested_path` reads a fixture below `🌱️value` at run time; the folder did not have it. Its panic poisoned a shared lock, on which `float_rounding_matches_canonical_fixture` and `macro_borrows_records_and_matches_json_vectors` stopped.
- The three are unproven until the repeat with the complete folder. It waits for the end of the hub check.
- Memory of the job alone: at most 446 MB in 13 readings (measured by remote-cache-exec). Its hub check runs on g1-m21 since 03:57:16.
- Read for the same gap: the vcs ledger reads only inside its own folder (and runs its Python oracle), the drawing scene and energy's editor read nothing at run time.

**Release build of the speed program (A) on a worker, prepared, not started.** `native-folders.py` laid two folders from the same bytes of live: 16,668 files under the source digest, 14 differ, all of the stage.

| Program | Source digest, computed here |
| --- | --- |
| old (live's text at 03:57) | `56456a9fde9ec9c53d79568425bed4e160bcb7ba9c84cf968eca38482b9dc61a` |
| new (`next-binary-speed-stage`) | `1bb61196797404e2709194ae10204f9f85d94de2bc5b7188b1e1161c9c7105b7` |

Still missing: the digest each built program reports itself, its sum, the peak memory and the time of the build.

## Broken arrivals

Two kinds, counted from the journals. **Missing file** (`half-sets.py`): a sent source names a file nobody has sent. **Missing name** (`half-names.py`, new tonight): the file is there but does not export what is imported.

| Window, 30 December | Sent sources, no tests | Missing file for over 1 minute | Half state in total |
|---|---|---|---|
| 05:26 to 12:50 | 1,514 | 203 (13.4 %) | 176 h |
| 12:50 to 18:25 | 454 | 18 (4.0 %) | 1.7 h |

Tests are left out because import lines inside test texts count falsely (all 7 "halves" of the hub were such). What changed in between: the watcher `half-watch-2.py` asks two machines at once and its stages are landed. The machines send as before, so this is the hub closing gaps, not a cure. The afternoon had fewer changes per hour (81 against 205), which may help too.

| Window | TypeScript puts | Missing name for over 1 minute | |
|---|---|---|---|
| 05:26 to 12:50 | 1,313 | 21 (1.6 %) | middle duration 22 minutes |
| 14:00 to 18:15 | 333 | 9 (2.7 %), one of them counted falsely | middle duration 32 minutes |

A lower bound of "does not compile": types, Rust names and packages are not judged.

## Everything arrives late on the machines that send (measured 18:20)

45 new files and 45 single edits sent in the last 3 hours, compared by checksum. "Not there" for an edit: the machine still holds another text or lacks the file.

| Machine | New files not there | Edits not there | `publish` step, middle of slow rounds |
|---|---|---|---|
| m03 | 30 of 45 | 21 of 42 | 162 s |
| m10 | 21 | 18 of 40 | 91 s |
| m18 | 18 | 14 | 36 s |
| m15 | 17 | 14 | 105 s |
| m21 | 12 absent, 6 other text | 7 of 33 | 40 s |
| m07 | 11, 1 other text | 9 of 42 | not read |
| m16 | 2 other text | 3 | at most 1 s |
| m08 | 0 | 3 | at most 1 s |

Three edits were absent on nearly every machine; probably deleted since, not looked at.

**Correction, 18:47:** I first wrote and reported that edits arrive and only new files are late. That was a misreading of my own table: "other text" is an edit that has not arrived. A second sample of 100 edits by an agent agrees (m10 59 not current, m15 51, m18 49).

- **Cause (read in the nearest commits, the store holds only binaries; medium confidence):** a machine applies in one short slice per round, along an order it fixes once and works off before it looks at newer entries. A round takes 80 to 290 s where the machine also sends, nearly all of it in `publish`. There is no special hold for new paths and no question to git on this side.
- **The git pack of 9.9 GB (18:12)** does not explain files missing before it.
- **So one cause feeds both directions:** the slow `publish` step, with its question to git, delays sending and receiving. g1-m16 sends too, runs build `48ceffa6`, and has neither delay.
- **Fetching one named file at once:** no way found in the running program without a restart. Whole: `late-new-files-at-receivers-2026-12-30.md`.

## Can git be made fast enough? No (measured on the hub, load 55 to 60)

The question for all names of the history: 807 commits, 1,930,436 names. The installed program allows 10 seconds.

| Variant | Seconds in all | Processor seconds |
|---|---|---|
| commit graph with changed paths | 78 | 16.3 + 1.0 |
| delta cache of 1 GB | 92 to 99 | 15.2 to 17.1 + 1.0 to 4.5 |
| one pack without file contents | not finished | stopped by hand after 11 minutes: 2.2 GB written, 3 GB of memory, others waited for the slot |

The processor time alone is above the limit. The last variant would also need a repack of 19 GB on machines with 5 to 25 GB free. The question grows with every commit.

## Broken references of the brief, against live

| Blocker | State |
|---|---|
| g1-server-3802, kernel `file-open-import` | whole: all 330 imported names of the kernel index exist (read, not compiled) |
| g1-m18-1329, Trinity | whole on live: all module files and paths of the six crates resolve; **not compiled**. At 18:13 m18, m21 and m10 had not received the five files of 17:38 |
| g1-m10-1090, `section/analytic` | the file is there, but g1-m10 renamed `conicalCap` to `sectionCone` at 17:49 and only the cone left. Stage `drawing-cone-whole-stage` from g1-m16 |

## Corrected
- `m16-asks-1-stage` (browser-pack) must not land alone: it reads a key that live's JSON does not have. `bring-missing.py` now holds back a file whose neighbour differs on its owner and was never sent.

## Missing names have not improved
The hub's watcher sees only missing files. The morning number was counted before the counter's false case (an export behind a comment sign in a text) was repaired, so both rows are slightly too high; to be counted again with the repaired script. The names check belongs into the gate (`set-gate-3`, in work) and into the watcher.

## What fills the slow rounds (g1-m03, 19:01, `publish-reasons.py`)

174 unsent files were worked on again within 20 minutes; 170 (98 %) for one reason: a new path nobody ever sent waits for the question to git's whole history, and one failure holds all of them, every round. Each is hashed and uploaded again before the rule is asked: 0.46 s a file, 124 s a pass; m03's own typical publish is 121 s. The rules are read in the text next to the running build, the counts are measured. In a sample of the store (16 of 256 folders, 18:39 to 18:54) 66 of 76 touched contents were in no journal.

**The relief existed and had blocked itself.** `relief.py` brings such files over from the hub since this morning. It lands nothing while a sending machine has over 300 entries to take in. Since 17:39 all of them have, because the held files make their rounds slow. m03's round: 117 s at 13:57, 154 at 16:08, 188 at 17:19, 252 at 18:12. One file refused for its size also held back 80 others (`m03-held-8-stage`). Asked of the main session at 19:07: an exception for relief stages, and leaving out a refused file alone.

Ready since 19:06: `m03-free-tickets-1`, `-tools-1`, `-staffage-1` (161 files). Every round of seven machines is written down in `rounds-evening.tsv` since 19:05.

## Broken on live, with the time it broke

| What | Since | State |
|---|---|---|
| Drawing host: `conicalCap` (18:36, second time) and `generatedSphereCap` | 17:49 | whole since 19:16, arrived from g1-m21 (names checked, not compiled) |
| Draw: Rust EPS writer calls functions that lie only on g1-m10 | about 18:12 | **not a break (corrected 19:38):** live's export crate does not mount the EPS module or `scope_geometry`, so neither is compiled. I had reported at 18:59 that draw's Rust cannot compile; I had not looked at the mounting |
| Draw: unit test of `scope-geometry` | 18:49, by a stage of mine | in the same set. I had searched for the folder's name and missed an import by `../../` |
| Staffage: `houseSiteId`, `dayTemperatureAtHour` | before 18:50 | found by `names-watch.py`; area on the hold list |
| Document library `browserRecoverySelectionV1` | 17:34 | landed (`m15-names-1`), tests not run |
| `browser-pack/🧬️raw` | 18:08 | whole, arrived by itself |

## What one publish pass costs: a model that holds for g1-m21, not for g1-m03 (20:20)

- 10 s for one question to git over the whole history (its time limit; seen as a gap of 10.2 s in a pass of m03).
- 0.3 to 0.5 s for each waiting file, hashed and uploaded again. g1-m21: 88 files, 47 s and 10 s, reported 60; after the relief 23 to 37 s.
- **g1-m03 does not fit:** 29 small files, about 17 s, reported 69 to 163 s. Three explanations were tried and do not carry it:
  - reading all journals (`stored_shas`, 369 MiB): the only file that would have caused it was an edit on its way; m21 has no such file at all;
  - large files uploaded again: 7 contents, 27 MiB in 15 minutes over the whole fleet, that is seconds;
  - its step report: shows no progress inside `publish`, so nothing can be seen from outside.
- **g1-m03's large files:** of the 55 listed (47 without any copy), 13 lie in the store with exactly their size, all of them ticket files. The other 42, among them all houses, exist on m03 only. I had hoped at 20:02 that the store holds them all; it does not.
- Machines let go of files about 20 to 30 minutes after a landing (m03 21, m21 about 29), because they take them in first.

## 21:46 Manifests that name what never arrived

`manifest-gaps.py` checks every Cargo manifest on live (ticket folders left out) for workspace members, path dependencies and target files that are not there. `manifest-watch.sh` runs it every five minutes since 21:42 and prints a gap once it stood in two looks. First result, 21:35: 5,888 manifests, 20 gaps in 5.

| Manifest | Missing | Since | Where it is | State at 21:46 |
|---|---|---|---|---|
| drawing (workspace) and its mounted scene | crate `canvas-output`, integration test | 20:29:56 | g1-m10 | `draw-canvas-output-stage`, 20 files, handed over; one new break in a test (`canvas::render` 11 of 12 arguments), so the hook stops it; not compiled |
| puzzle 2d unit tests | `gesture-scope.rs` | 19:06 | g1-m21 | `puzzle-gesture-scope-stage`, 1 file, dry run exit 0; not compiled |
| 📕️norm/🚪️io | `🔬️exactness/🦀️.rs` | 23 December | hub's copy of g1-m20 | `norm-exactness-stage`, 1 file, dry run exit 0; not compiled |
| 🌎️hub stdio composition | 15 test files under `🤖️generated` | 27 December | assumed to be generated at build, not checked | open |

g1-m20's copy holds about 100 more unsent 📕️norm files (12 to 20 December). Not judged: some may have been renamed or removed on live since.

## 21:46 g1-m22 before the small compile

- 77 texts were set aside there in the six hours to 21:18. 28 had never been sent and were not on the hub: 24 are saved now (`m22-lost.sqlite`), 4 older texts of `🌎️hub/Cargo.lock` are refused as too large and exist only there.
- 29 files written after the 08:58 copy are saved (`save-late.py`, table `late`).
- The set-aside count rises without a compile, so it cannot serve as a strict before and after comparison. The main session decides the rule; nothing has been compiled there.

## 22:23 Rust files that never arrived: 30 gaps, 28 closed

`module-gaps.py` checks the Rust files that arrived in the last 24 hours: does every module and every included text they name exist on live? At 22:14 it found 30 gaps in 19 files of 1,163. `bring-modules.py <machine>` read the missing files, and what they name in turn, from their owners: 37 files in four stages (g1-m10 13, g1-m18 13, g1-m21 10, g1-m15 1), landed by the main session by 22:22. Nothing of it is compiled yet.

- The worst one: `value/🧬️retained-clone/🔗️projection` declared `mod retirement;` from 21:14:42 to about 22:21 without the file. Every crate above the value library failed, on every machine. The compile of the new sync program found it, not my watcher: `half-watch-2.py` had been stuck on one question to g1-m10.
- At 22:23 one gap is left. `block/🔀️exchange/📤️brep-source/retained-plan.rs:158` (g1-m16) names a file that is on live by a path with twelve steps up instead of six. That is a mistake in the text, not a missing file.
- `gaps-watch.sh` runs both checks every five minutes. It asks no machine, so it cannot get stuck on one.
- `draw-canvas-output` landed with the 12th argument of `canvas::render` (`&[]`) in four test calls; that is the only difference from g1-m10's text.

## 22:06 Publish alarm

Rang at 21:50:10 (g1-m03, m10, m15 more than half over their baseline), the relief routine was held at 22:06. I had let my watch on the file expire, so 16 minutes were lost.
