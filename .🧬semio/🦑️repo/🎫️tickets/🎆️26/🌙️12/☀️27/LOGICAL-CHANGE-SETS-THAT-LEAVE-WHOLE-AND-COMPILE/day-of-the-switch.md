# 🎚️ The day of the switch on the hub

Written 31 December 2026, 06:30, from the text of steps 3 and 4. Nothing here has run. The switch and every `publish` that reaches live wait for the coordinating session's word.

## Tomorrow morning: one hour (written 31 December, 16:25; times are estimates, not measured)

**Tonight, as each part gets clean** (coordinating session lands):
| | Part | Needs |
|---|---|---|
| A | `a-change-command-answers-at-once` | its test and types, yes for g1-m06 |
| B | `materialise-has-both-halves` with `rebaseline-tests-know-the-kept-rule` | `rebaseline-joint` green, types, own texts, worker-readiness asked (it lies below the sync's folder) |
| C | `third-step-of-set-gate-3` (page third-step-landing.md; restarts `agent` and `spool`) | joint run `gate-mended-joint-CHECK-ONLY` green, types with importers, own texts |
| D | together, in this order: fourth step, path-modules, gate-checks, change-sets-are-told, names-and-frozen-values, keeps-own-text-and-holds-refused, and `a-landing-tells-its-native-search` (unsent work of g1-m06 in the same file) | the same joint run, and `native-search-over-gate-CHECK-ONLY` for the last. **D never without its last two parts:** one keeps the author's text, the other keeps g1-m06's work |
| E | dry trial: `switch-day-cases.sh --dry` over live's text, all 11 cases | D live, or over the joint stage before |
| F | two real cases on a worker: good, broken (one slot of 1,536 MB each, about 2 minutes) | E as expected, a turn from remote-exec |

**In the morning, only if A to F are done:**
| Minute | Step | Seen when it is right |
|---|---|---|
| 0 | `repo land change status`, `path-modules-live.ts` once, free disk above 28 GiB, no landing under way | "Nothing waits on this machine" |
| 5 | word of the coordinating session; what the restart of the hub's `agent` interrupts is named (its running actions drain; every restart needs a new priority proof) | written yes |
| 10 | land `switch-asked-on-the-hub-stage` (one file), start the hub's `agent` role anew | `guardModeV1` says `asked` on the hub, `off` elsewhere |
| 15 | first real set: `lowpoly-zip-limit-returns` (3 files): `begin`, copy the texts, `publish` | exit 0, three files within milliseconds, seconds and memory noted |
| 25 | a deliberately broken set in the trial checkout, never on live | exit 1 with file, line and error; nothing sent |
| 35 | second set: a small TypeScript one that is clean by then | as at 15 |
| 45 | `status` empty; figures on this page; message to all sessions with change-sets-in-ten-lines.md | |
| 60 | end, or the way back | |

**Way back at any minute:** land `switch-off-on-the-hub-stage`, start the hub's `agent` role anew, `status`, release or revert what is open.

**Checked on 31 December, 16:20, over the staged text:** the hub reads `asked`, with and without its origin in the environment; g1-m07 reads `off`; live's present text reads the new word as `off`. So the switch file is harmless as long as the gate is not live, and on every other machine.

**Not clear yet:** the tests of lowpoly on a worker (live-is-whole compiles it). If they are not green in the morning, the TypeScript set goes first.

The mode is read when the hub's `agent` role starts: after the switch file is changed, that one role is started anew, also on the way back to `off`. `begin` and `publish` read it at each call.

## The first real sets

| | Files | Why |
|---|---|---|
| 1 | `lowpoly-zip-limit-returns-stage`: 3 Rust files (limit, message, test), crates lowpoly-model and lowpoly-io | They need each other: the import names a fault the second file defines. Small, wanted on live, nobody has touched them for six hours, and it proves the Rust way. Its tests must have been green on a worker before |
| 2 | Raster session catalog of g1-m18: 4 new files (`m18-code-42-stage` without the Tree file) | Proves new files and the TypeScript way; live already refers to one of them |

Not the solid cut: it repairs live and lands the usual way as soon as its tests are green. Not the table entries with their nine locks as the first set: a lock is the likeliest reason for a refusal, and a first set should say something about the way, not about locks. They come third.

Order for each: list of files and sums to the coordinating session, its word, `begin`, copy the staged texts over the held files, `publish`, note the time of every line, then read in the hub's journal that all files stand in one change set.

## The deliberate cases

All in a checkout of their own in a temporary folder with its own store, never in the live tree: **a broken text held in the hub's tree would still be read by every stage copy and compile the hub makes from it.** A folder in the tickets does not help either, the gate asks nothing about files there.

| Case | What is done | What must be seen |
|---|---|---|
| broken | a type error in a new file, `publish` | exit 1; file, line and error; nothing in the trial store; the retry loop does not try it again |
| unfit lock, not by the set | the lock lacks a line before `begin` | the set is held; lock and workspace are named; the words "does not build" do not appear |
| lock broken by the set | a dependency without its lock line | refused; manifest and missing line named |
| edited after `publish` | no worker given, `publish`, edit, then a worker | not sent; one message "edited"; after a new `publish` it leaves |
| begun and forgotten | `begin`, 15 minutes nothing (injected clock for the first try) | one message, exactly one; the set stays |
| no worker | drain mark on the trial machine | returns after 10 minutes at the latest; stays; one message; leaves after the mark is gone |
| replaced meanwhile | another origin writes a member into the trial store | held, file named; the own text is kept |
| one file refused by the sync | a member is refused | the whole set stays |
| command killed | end `publish` in the middle | the role takes the wish over, nothing is lost |

The first five were asked for by the coordinating session; the others are what I want to see before a second machine. Each compile case costs one worker slot of 1,536 MB for about two minutes: three cases, three slots.

## Measured on the day

For each set: seconds from `publish` to the answer and to the last file in the journal, seconds of compiling, peak memory of the author's process (last figure 147 to 535 MB for laying the folder) and of the role while nothing waits.

## Stop and way back

Stop: a member leaves without the others, a set waits over 15 minutes without a shown reason, or the hub falls below 25 GiB free. Then the switch goes to `off` (one file, and the hub's `agent` role anew), `status` is read, and what is open is reverted or released with a reason. `status` must be empty afterwards.

## Mended in the texts

`changeBegun` promised that a complete change leaves by itself after its minutes. Where the mode `asked` works, `begin` now says that the set leaves only after its compile (`change-sets-are-told-stage`).

## Mended before the switch (31 December, 14:50)
The dry trial found two faults: an author's own text could be removed with the group's folder, and a refused file did not hold its set. `gate-keeps-own-text-and-holds-refused-stage` (6 files, ea46d8b4…, after change-sets-are-told) mends both. **Not run yet.** It lands together with step 4; without it, no switch.
- Joint run: `gate-mended-joint-CHECK-ONLY-stage` (63 files, efa03390…), 23 test files, in place of gate-of-change-sets-whole-CHECK-ONLY. It also contains gate-knows-names-and-frozen-values and path-modules.
- What the gate does not cover: a text the sync replaces before the first `publish`. The gate has not recorded it; the sync has set it aside itself, and it can be read back there. So: `publish` soon, not at the end of the day.
- A refusal the sync writes only after the release is not seen by the gate. The sync does send a released set together; see the measurement below.

## Does a set arrive whole? Measured on 31 December, 15:05 to 15:23 (`sent-together.py`)
| Set | Held on the hub | Hub's journal, first to last entry | Written on the receiving machine, first to last file |
|---|---|---|---|
| 3 new files | 45 s, none left early | 12 ms | under 0.5 ms (g1-m07, m10, m15) |
| 60 new files, one of 2 MB | 5 s, none left early | 211 ms | 4.6 to 6.2 ms (g1-m07, m10, m14, m15, m18, m21) |
| the same 60, changed | 5 s, none left early | under 1 s | 5.9 to 7.6 ms (g1-m07, m10, m15, m21) |
| 17 files of an ordinary landing | not held | 60 ms | under 5 ms (g1-m07) |

- They arrived 3 to 11 s after the release, by the clocks of the machines, which may differ from the hub's.
- **So: together, but not in one step.** The journal has one entry per file and the receiver writes one file after the other. For about 5 to 8 ms a program can see part of a set.
- Not shown: a sync that is ended in exactly these milliseconds; a machine that is far behind (g1-m03 had not yet written the files after nine minutes); sets above 60 files; contents above 2 MB.
- **The command itself was slow:** `begin` 25 to 49 s, `publish` 31 to 39 s, `status` 22 s, because each call first copies 4,500 tool files (about 700 MB of memory). Without the copy the same modules load in 0.2 s. `a-change-command-answers-at-once-stage` mends it and lands before the switch.

## The gate is officially green, and the dry trial is as expected (31 December, 16:56 and 16:59)
- **Joint run:** 23 of 23 test files, OFFICIAL yes, `gate-mended-joint-CHECK-ONLY` 5fc43fdc… (67 files).
- **Dry trial** (`switch-day-cases.sh --dry --stage=gate-mended-joint-CHECK-ONLY-stage`, stand-in for the worker, 16:57 to 16:59): **11 of 11 cases as expected**, 156 to 169 MiB each: good, broken, unfit lock before, lock broken by the set, edited after publish, forgotten, no worker, replaced meanwhile, member refused, refused and replaced together, command killed.
- **Real cases:** good and broken, between 17:30 and 18:00, on the word of remote-exec, one after the other, the good one first. Avoided: g1-server, m21, m18, m10, m07, m03, m19: `SEMIO_TRIAL_AVOID=g1-m21,g1-m18,g1-m10,g1-m07,g1-m03,g1-m19 sh switch-day-cases.sh --case=good --stage=gate-mended-joint-CHECK-ONLY-stage`. That way has never run: the source goes from the trial checkout through this checkout's transport.

## Landing folders of the gate (31 December, 17:26; replaces rows C and D of the table above)
| Order | Folder | Files | Condition |
|---|---|---|---|
| before or after | `rebaseline-tests-know-the-kept-rule-stage` | 7 | its own two test files green |
| 1 to 4 | `gate-mended-landing-1-stage` to `-4-stage` | 58 | tests 23 of 23 and types clean (done); guard on the text files made exact; would-promote; own texts |
| 5, **needed before the switch** | `gate-mended-landing-5-land-command-stage` | 4 | `land-command-over-gate-CHECK-ONLY` green; yes for g1-m06 |

Why 5 is separate: the land command hands the gate its journal. With the switch off nothing needs it, and g1-m06 has unsent work in that file. **Without step 5 `begin` and `publish` would run without a gate even with the switch on.** So on the day: check first that `🚉️land/⌨️command/🟦️.ts` hands on `journal`.

**The check instead of a line** (17:35): `a-switch-without-its-journal-refuses-stage` (3 files, after step 4). With the switch on and no journal handed over, `begin`, `add` and `publish` refuse with a sentence in the caller's language; `status`, `release` and `revert` stay open. It lands before the switch; `switch-asked-on-the-hub-stage` names it and step 5 in its `after`.


## Lock files in two sets (case of 31 December, reported by live-is-whole)
- `🌎️hub/Cargo.lock`: g1-m18 at 17:20:40 (d72ee8ec), g1-m21 at 17:21:08 (55eb712a). The second lacked `semio-s-artifact-stdio-psd-compression`, which the first had brought. Both manifests were complete on live; only the lock lost a line.
- **Rule for the gate (open, after the switch):** a lock in a set is no text to compare or join. If the lock on live changed since the set was begun, it is made anew from the joined manifests (`🔀️lock-correction`, live since 17:02) before the compile, and the made one leaves with the set. Until then the lock watcher corrects it afterwards.
- To find out first: where the gate lays the author's bytes over the newest journal version (`🔌️adapters/🟦️.ts:105`), whether a stale lock fails the check with a clear reason or passes unnoticed.

**18:57: both real worker cases as expected** (good 35 s, broken 15.7 s; switch-day-cases-2026-12-31.md).

**19:06: step 5 is now `land-command-test-keeps-to-itself-stage`** (0a467b9d…, 4 files, OFFICIAL yes, nine of nine); it replaces gate-mended-landing-5 (3401315d…), only one line of the test differs. `switch-asked-on-the-hub-stage` names it in its `after`.
