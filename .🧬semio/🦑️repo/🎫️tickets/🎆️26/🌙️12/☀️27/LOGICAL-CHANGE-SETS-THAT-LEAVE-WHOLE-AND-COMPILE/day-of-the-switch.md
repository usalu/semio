# 🎚️ The day of the switch on the hub

Written 31 December 2026, 06:30, from the text of steps 3 and 4. Nothing here has run. The switch and every `publish` that reaches live wait for the coordinating session's word.

## Before

| Condition | Proof |
|---|---|
| Live: third step, fourth step, `path-modules-beside-inline-ones`, `gate-checks-by-carried-source` | landing records. Tested together as `gate-of-change-sets-whole-CHECK-ONLY-stage` (sum 33e7e6e64222…, 47 files, 19 test files, waiting since 06:30); step 3 lands alone, the rest as one landing |
| Worker's answer to a good and a broken set | done: g1-m17, 05:55 and 06:18 |
| `repo land change status` on the hub says that nothing waits | the output |
| `path-modules-live.ts` once over all of live | its list to live-is-whole |
| The page for agents lies in the repo and `repo land change` without a verb names it | `change-sets-are-told-stage`, sum f26b6c4381f1…, 5 files, after `gate-checks-by-carried-source`: new page `📓️change-sets.md`, a link in the hybrid model, the text of `begin`. Not run |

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
