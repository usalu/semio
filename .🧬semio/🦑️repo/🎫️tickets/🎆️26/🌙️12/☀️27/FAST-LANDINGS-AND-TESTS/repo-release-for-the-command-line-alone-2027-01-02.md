# 🪚️ Can a new `repo` go out for the command line alone? (2 January 2027)

Asked by the coordinating session: `cargo` books 3,584 MB on the Macs for a usual peak of 767, because the installed `repo` of December does not know today's rule. By reading live's code only, by a helper and partly by fast-landings itself (marked ✔). Nothing was run, no Mac and no store was asked. change-sets has not answered yet.

Paths: `R` = `🤝️shared-worktree/🔁️replica`, `I` = `💻️client/🔌️mcp/📥️installation`, both below `🧰️framework/🛍️products/🦑️repo/🔨️modules`.

## Short answer

Not as the code stands. But the gap is small and can be named: **one publication serves both uses, and one way into the sync asks no hold.** A release that is published for the command line only, by a way that exists already ("green"), touches neither of the two.

## The ways by which the running sync gets a new program

| Way | Asks the hold `native`? | Takes its file from |
|---|---|---|
| the daemon's timer, every 5 minutes | yes ✔ | `v1/native`, promoted records |
| the boot program (adopt, gate, take-over) | yes | `v1/native` |
| **the updater, `R/🏃️daemon/🔄️update/🦀️.rs`** | **no** ✔ | `v1/bootstrap/code/<digest>/bin/repo-…`, or a local build where `native/build.json` exists |
| mesh `adopt`, sent by a peer | no | the sealed snapshot it is sent |
| `stage-native`, by hand | no | any file |

The updater compares the digest of the native sources in ITS OWN worktree with the digest the installed program was built from ✔. When they differ, it looks in the store for a program built from exactly those sources and takes it after a self check. So it is not a release that sets it off but the presence of such a program.

## Why that matters

- Every publication to `v1/native` also puts the program into `v1/bootstrap/code/<digest>` at once, before any promotion. Built from live's sources, it is exactly what the updater of every up-to-date Mac looks for.
- The digest covers all `.rs`, `.json` and `Cargo.toml` of the framework, the hold file among them.
- Both holds (`native`, `self-reinstall`) have to be lifted for any publication or automatic install; lifting both also lets the timer take every promoted record.

## The three ways

| Way | Judgement | What is missing | What could go wrong |
|---|---|---|---|
| 1. Release for the command line only | **the one to build** | publishing "green" only: the receipt exists (`publishGreenRepoReleaseV1`), but today's install also writes `v1/native` beside it; a hold per use, so that `self-reinstall` can be lifted without `native`; and the updater has to ask the hold `native` too | a Mac with `native/build.json` builds and takes its own program whatever we publish: first look which Macs have that file |
| 2. Built with today's sync source inside | no | there is one digest for everything, so a command-line change always looks like a new sync; a false digest would be a lie in the record | a Mac takes it believing it is the old one |
| 3. None until the next sync goes out | safe, but it costs what it costs today | nothing | the updater's gap stays open all the same |

A fourth, without any release: install by hand on each Mac, `--install-despite-hold`. It publishes nothing and a fleet Mac's entry is not touched. It costs one build a Mac, about the memory we do not have.

## The trial that proves it

A scratch home, store and worktree with their own machine name, and a copy of today's sync program running there, longer than 45 minutes (dwell 30, quiet 10).

1. Control: put a program for the scratch worktree's digest into `v1/bootstrap/code`. The sync has to take it. Without this run an unchanged sum proves nothing.
2. The real case: publish green only, install the command line from it, change one source of the command line. The sum of the sync's program must stay the same to the end.
3. The same with an old promoted record in `v1/native` as a trap, and once with `native/build.json`.

Before it: make sure that nothing in the scratch home registers a LaunchAgent or a mesh service. Not looked up yet.

## Open

- Which Macs have `native/build.json`, and how old their running sync's own updater is: what counts on a Mac is its December program, not today's source.
- change-sets' view, and its proof of this morning that a running Mac does not take the copy of 70 from the store.
- The page one-repo-release-2027-01-02.md was not found under that name in my folder, the shared notes or the neighbours' tickets; the four additions wanted there: `cargo`'s booking rule, the clear no for `cargo`, the late first start of the tool server, measured peaks.

## What the smaller start of `cargo` gains (measured by `lean-builds`, received 2 January, 11:38)

Share of seven days in which one `cargo` could begin, with the floor and the lane kept free and no memory pressure:

| Least demanded | g1-m07 | m10 | m15 | m16 | m17 | m18 | m21 |
|---|---|---|---|---|---|---|---|
| 3,584 MB (installed program of 21 and 22 December) | 12 % | 8 % | 0 % | 4 % | 19 % | 7 % | 2 % |
| 2,112 MB (code since 23 December, 14:40, `efdf149e663`) | 28 % | 28 % | 7 % | 29 % | 39 % | 33 % | 21 % |
| 1,664 MB (the same code, `cargo check`) | 38 % | 37 % | 18 % | 42 % | 47 % | 44 % | 33 % |

- Of 52 waiting calls held up by this since 1 January, 14:37, 15 would have begun while they waited.
- The limit: it only lets a build begin; a large unit then waits for its own growth.
- Proof and method: `steps-above-2-gb-preset-and-peak-2027-01-02.md` in the ticket folder of `lean-builds`.
- Perhaps also in the release: the row for `semio-native-transpile` in `unitPeakClasses`, if the measurement of tonight gives a clean figure.

## Answers of `change-sets` (2 January, 12:12, by reading)

- The updater asks no hold. It takes a program from `v1/bootstrap/code` when that was built from exactly the native sources of its own checkout; the program of 21 December has the same way.
- Nobody in our code writes `native/build.json`; the hub has none, the other Macs are not known.
- Its proof of this morning does not cover this way, because its trial checkout holds no native sources. So the scratch-home trial must have them, otherwise it proves nothing.
- Nothing of `repo` is published into the store before g1-m14 is quiet. A release for the command line alone must never go through `v1/native` or `v1/bootstrap`.
