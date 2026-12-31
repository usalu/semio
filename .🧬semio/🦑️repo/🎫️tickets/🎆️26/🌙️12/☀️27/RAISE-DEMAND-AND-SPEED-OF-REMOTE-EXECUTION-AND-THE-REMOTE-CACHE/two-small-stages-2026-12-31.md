# Two small scheduler stages, 31 December 2026

Nothing was run: no test, type check, cargo build or light run. Done only: single-file syntax checks of the TypeScript files (`bun build --no-bundle`), JSON parsing, and the two Python models against their case files (own-answer printed the expected table; lend matched every case).

`L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution`, `B` = its parent, `F` = `B/🚢️fleet-status`. Stages lie in `~/.local/share/semio`.

## 1. a-marked-machine-says-its-own-answer-stage (rebuilt, no native input)

Sum: `93154e9a99f5e6c0418bed2e03e649ab9ff7b3117c3e34e85a3d4195f5917964 7 a-marked-machine-says-its-own-answer-stage`
After: `room-is-judged-at-the-units-size-stage`, `a-closed-machine-takes-small-units-stage`, `one-reading-operation-passes-a-drain-mark-stage`.

The sentence in `worker.why` of a marked machine keeps the mark and ends with what the machine answers itself: "on its own: would accept a unit (N MB free)" or "refuses (N MB free): reason", en and de, cut at 400 characters. No schema of the table, no reader and no server changes, so **no landing risk**: an older reader and the native `repo fleet status` read the same closed row and show the longer sentence in their `fleet.why` line. No placement reads it.

Why not the typed field of the order: besides the two Rust files, `🌐️remote-execution.json` and the fleet-status schema are native inputs (`include_str!` in `📊️status/🦀️.rs`, `📝️worker-report/📤️contract/🦀️.rs` and others). The first build of this stage changed both.

Files: `L/🗓️scheduler/🟦️.ts`, `L/🗓️scheduler/🚰️drain/🧬️schema/🔣️.json` (two texts; no Rust file embeds it), new `…/🧪️tests/🪞️own-answer/{🔣️.json,🟦️.ts,🐍️.py}`, and two existing tests that compare the whole sentence (`…/🚰️drain/🧪️tests/🟦️.ts`, `…/🐜️small/🟦️.ts`).

Run: `…/🪞️own-answer/🟦️.ts`, `…/🚰️drain/🧪️tests/🟦️.ts`, `…/🐜️small/🟦️.ts`, `L/🧪️tests/🔎️why/🟦️.ts`.

Red on the base text: "the live table: marked …" (7 cases) on "the mark and the machine's own answer"; the cut test; the two edited sentence assertions. Green guards: model agreement, "not marked", "the own answer places nothing".

## 1b. a-marked-machine-says-its-own-answer-NATIVE-HOLD-stage (do not land now)

Sum: `e1b49b1a51ca1d4f9bca5fe8cc58c894dfd596fd6ea9748180a9404f86df22b5 7 a-marked-machine-says-its-own-answer-NATIVE-HOLD-stage`
After: stage 1.

The default summary of `repo fleet status` shows only the code `(cooling-down)`. This adds the sentence to that line. Stage 1 is complete without it. Files: `F/📇️summary/🦀️.rs`, `F/🖨️render/🦀️.rs`, and what they need: `F/🧬️schema/🔣️.json` (`attention.reason`), `F/🟦️.ts`, new `F/🧪️tests/🪞️held-reason/`. It also shows the sentence for a machine in cool-down, which has the same code. No change to `FleetLoad`. Red on base: the two "summary lines carry the reason" tests. No Rust test was added for the two Rust lines.

## 2. an-opening-ends-with-its-watcher-stage

**31 December, 13:40: laid on live itself**, sum 07aa2bcffb12d17e1b00e7f9370bdbed4d3d9a6c59386723c10c7f21313b616f (13:47, with the test "a unit that runs when the lend ends…", asked for by the coordinating session, which read the text and has no objection), 7 files, after nothing. By word of the coordinating session no machine opens again before it is live. Everything that belonged to the small units, the named passes and the machine's own answer is out of it; those stages must be laid on top of it later. The text before is kept in `rce-watch/dropped/an-opening-ends-with-its-watcher-stage-on-the-chain`. The rest of this section describes the text before; what a lend does is unchanged. Each changed file parses; tests and types have not run. Red side: `an-opening-ends-with-its-watcher-red-CHECK-ONLY-stage`. It works only once the hub's scheduler runs the new code; until then a lend row leaves the machine shut. The opening scripts (`open-m10.sh`, `open-m18.sh`, `open-with-both-watchers.sh`) now start `lend-for-units.py`: the mark stays, a lend of 4 minutes is renewed every minute. Tried on a made-up machine with a made-up command (`lend-for-units-try.py`): disk, memory danger, new sync process, a mark set by a person, failed renewal, signal, sudden death of the watcher; in all seven the machine was shut afterwards. Not tried against the real command, which does not exist on live yet; the script refuses to start until the hub's scheduler knows a lend.

Sum: `4aa3bcf914d1005cfe945a79fba821b0b2126b6fc170c2f0a95a6bd4690b7aa9 7 an-opening-ends-with-its-watcher-stage`
After: `a-closed-machine-takes-small-units-stage`, `a-marked-machine-says-its-own-answer-stage`.

`drain lend <origin> --for=5m [--by] [--reason]`, at most 10 minutes, renewed by the same command, never past the mark's end. While it runs the machine takes compile units and other build steps without a gate class. Gate classes, checkout tests, remote operations and class openings stay as if it were marked. `set` and `clear` end a lend.

**Deviation from the order:** the opening is a row of its own (`lend.<origin>`, its `untilMs` is the `openUntilMs`), not a field on the mark. Read in the code: `Row` has `additionalProperties: false`, so one unknown field makes the whole marks file "damaged", and a damaged file drains nothing. An older reader would then open **every** machine and drop every class mark. An unknown row name leaves it shut. A test states both.

Files: `L/🗓️scheduler/🚰️drain/{🟦️.ts,⌨️command/🟦️.ts,🧬️schema/🔣️.json}`, `L/🗓️scheduler/🟦️.ts`, new `…/🚰️drain/🧪️tests/⏲️lend/{🔣️.json,🟦️.ts,🐍️.py}`.

Run: `…/⏲️lend/🟦️.ts`, `…/🪞️own-answer/🟦️.ts`, then the drain tests of stage 1, `…/📥️read-files/🚰️drain-pass/🧪️tests/🟦️.ts`, and the placement and demand tests under `L/🗓️scheduler/🧪️tests`.

Red on the base text:
- "the scheduler: a lent machine takes compile units…", "…a class mark stays…", "…a lend of ten minutes…": the `assigned` assertions.
- "lend needs a mark…": the first `toThrow(/m14 is not drained…/)`.
- "the file a lend writes…", "without a renewal…", "the live table keeps the mark…": the `lend` command itself is unknown.
- Green on the base, as guards: the model agreement and the five cases that expect the mark to hold.

## Doubts

- Stage 1 gives the own answer as a sentence, not as a field a program can read. A field needs a native landing and a way for older readers.
- A very long mark reason plus a long answer (or the lend clause of stage 2) is cut at 400 characters, the end of the own answer first.
- "Compile unit" includes the units a test build needs: they may enter a lent machine, the test run may not.
- What runs when a lend ends finishes, as with a new mark.
- There is no "take the lend back" command: a new `set` ends it at once, else it runs out. A `--for` below one minute is not possible.
- A lend row counts against the 64 rows of the marks file.
- A hub scheduler that was not restarted with stage 2 ignores lend rows (stays shut), although the command accepts them.

## an-opening-ends-with-its-watcher: red at 15:04, mended 15:05

- First run of 07aa2bcf…: four files green, the new lend test 9 of 14. Cause in the stage: `declinedByDrain` refused work tied to a drained machine without asking whether its mark is lent open. So a tied unit never reached a lent machine.
- Mended: one condition, `plainActionV1(operation)&&this.lentUntil(pin)!==undefined`. New sum e4b102e64a740dcdec8ef20537edb9b8c38dcbdbc043f514f5cffe024f77171d, 7 files. Queued again: `…-acef6e04-1798725943258`. Types owed.
