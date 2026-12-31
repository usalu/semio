# 📮️ A landing order that a program can prove (31 December 2026)

For everybody who hands over a stage. Run from this folder with `python3 -I <program>`; `<stage>` is the folder's name below `~/.local/share/semio`. None of them writes on live.

| Question | Program | Answer |
|---|---|---|
| Does it still fit live? | `stages-against-live.py <stage>` | FITS, PART (some files live already), MOVED, LIVE |
| Are its types judged, also while a joint check still runs? | `direct-list.py <name>` once, then `judged.py joint-types-<n>-CHECK-ONLY <name>` (here the name without `-stage`) | CLEAN, NOT YET, ERRORS with file and line |
| Which exported types change? | `exports-changed.py <stage>` | none, or each one; only then can a file further away break |
| Has every receiving machine what the changed files newly load? | `receivers-have.py <stage>` | asks all 15 machines anew |
| Do the machines run `repo tools setup` again? | `starts-tools.py <stage>` | tools stays, RUNS tools AGAIN, THE PLAN CHANGES |
| Which roles restart, and when? | `bun restarts-roles.ts <stage>`, from the root of the checkout | per role: its own code or code it only uses, and the waiting times, by the sidecar's own functions |
| The order itself | `write-order.py <stage> <page> --tests <file> --papers <file>` | a page with command, dry run, machines, roles, files in order, way back, papers, tests for afterwards; NO ORDER when machines or tools say no |

**What CLEAN covers** (agreed with the coordinating session, 05:36): every TypeScript file of the stage, every direct importer, those that reach it through a package name or name a changed JSON file. Not the importers of importers: they are judged later in the same check, and an error there rolls the stage back.

**What stays with a person:** the tests and what a red one means, would-promote, the meaning of a changed text, Rust, `import * as`, and a new key in a table that was loaded before.

The coordinating session's landing tool asks the machines itself since 05:10. A roll-back passes with `--receivers-read="roll-back of <stage>"`; the order names the command.

Tests of the programs: `receivers-have.py --test`, `apply-stage-receivers-test.py`. `judged.py`, `starts-tools.py`, `direct-list.py` and `exports-changed.py` have no test of their own yet.
