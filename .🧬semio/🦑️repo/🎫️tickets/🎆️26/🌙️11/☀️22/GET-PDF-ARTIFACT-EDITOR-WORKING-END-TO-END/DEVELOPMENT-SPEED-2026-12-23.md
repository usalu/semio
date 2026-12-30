# Development speed: what slowed 23 December down, and the long-term fixes

Scope: one 16 GB Mac, one compile slot, several agents. Figures are from this day's logs unless marked as an estimate.

## Where the time went

| Loss | Measured | Cause |
| --- | --- | --- |
| describe6: full plugin build, then a crash in the last step | 114 min in the queue, 80 min of it compiling | the viewer listed no commands; only the finished component noticed |
| describe7: refused before compiling | 27 min | the storage gate did not count finished units of another source cut |
| describe8: full build again | 142 min | unit hashes appear to depend on the path of the source cut, so 1,370 units were rebuilt |
| Last link refused memory, two restarts | about 40 min | nested processes charged twice; an inner run gets a small grant |
| App assembly check of all formats | about 65 min, no result | bundles of up to 5 GB per unit, 9 GB of output, disk full |
| describe11, same cut, memory reserved | 130 s for the build pass | this is what every repeat should cost |
| App did not start after the launch | found at once in the browser | six missing arguments; the typecheck had waited in the queue all day |

About six hours went into building the same code repeatedly. The PDF code itself caused one of these losses.

## Fixes, in order of value

### 1. Rebuild only what changed
- Compile every source cut under one fixed path per lane, so hashes stay equal across cuts. In progress: `STABLE-UNIT-PATHS-2026-12-23.md`.
- Correct the byte-order mistake that makes the cleanup delete units that are still needed. Fix written, queued.
- Let describe, browser build and launch use the same component set and lane, so that one build serves all three.
- Acceptance: a one-line change in a PDF leaf crate gives a served editor in under 10 minutes. Put this into the benchmark suite, so a regression is noticed the same day.

### 2. Find mistakes before the slow step
- Run the typecheck of changed TypeScript folders on every change, outside the Rust queue. It needs no compiler slot, only a memory budget.
- Keep `every_app_assembles` as a permanent law test per plugin. It runs in 0.7 s once built and would have replaced describe6's crash.
- Start the served app in a headless browser as a smoke test after every change to the app frame: it opens, shows a page, no error in the console.
- Fail a gate before preparation, not after 25 minutes: storage, memory and toolchain checks belong at the start of a run.

### 3. Make preparation cheap
- Reading the project graph took 8 to 17 minutes per run, for an unchanged tree as well. Persist it by content and update only changed owners.
- Do not let a promoted tool version discard the whole graph.

### 4. Smaller units
- `semio-hub-stdio-component` links with up to 6 GB; `cad-editors` and `cad-viewers` peak at 5 GB. Split bundles by format and load them on demand, so that a PDF change never links CAD.
- Generic code instantiated per app is the likely main cost (estimate). Measure with `-Zprint-mono-items` or `cargo llvm-lines` before splitting.

### 5. Trustworthy resource accounting
- Charge each process once, with its outermost grant.
- Size the grant of a run by its largest known unit, not by the history of its class.
- Repair the memory warden's source list; today it could not start again if it stopped.
- Read-only and dry-run commands must never promote tools.

### 6. More machines
- None of the 22 fleet machines is ready: 11 or 12 need a person (permissions, power, disk), nine have software faults. Details in `FLEET-COMMANDS-2026-12-23.md`.
- Even two working machines would separate the launch build from the tests, which today wait for each other. Compile and test jobs should be the first remote jobs, because they are pure functions of the source cut.
- A machine with 32 GB or more would remove the memory losses above.

### 7. How agents work together
- Prepare patches on copies while a build holds the tree, rehearse all of them together, then land in small groups with a compile after each. The rehearsal found 13 certain compile errors and several real bugs before any compile.
- One owner per file set, one landing script, one person who gives the go.
- Check scripts must verify results (the saved file, the visible page), not the position of a panel. Today 28 of 40 checks failed; the saved files that were read independently were correct.
- Read the code before proposing a fix, and state what is measured, read or guessed. Several hours were lost to confident forecasts that a small experiment would have disproved.

## Recommended order

1. Stable path and byte order, before the next plugin build.
2. Typecheck and browser smoke test outside the compile queue.
3. Accounting, warden, grant sizing.
4. Two fleet machines for tests.
5. Persistent graph, then splitting the bundles.

Expected effect (estimate): a plugin change takes about 10 to 20 minutes instead of two to three hours after step 1, and step 4 removes most of the queueing.
