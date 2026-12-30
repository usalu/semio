# 🔤️ Child output arrives whole: stopped before the checkout (30 December 2026)

Nothing was staged, changed or run. An unlanded stage already holds every file of this task. The brief says to report that instead of working around it.

## Measured (30 December, read-only comparison of files)

- `~/.local/share/semio/stream-decoding-stage` (session `worker-readiness`, last written 28 December 06:39, 35 files) holds all seven places: rows 1 to 7 of the task (strict-parse, contract capture, cache broker, gate decision, orphan images, orphan state roots, stall). None of the seven is landed.
- 34 of its 35 bases equal live. The one that does not is `🌐️remote-execution/🛰️sidecar/🗄️cache/🧒️maintenance/🟦️.ts`.
- The shared reader is already live: `🧰️framework/🔨️modules/🏃️process/📥️capture/🔤️stream-text/🟦️.ts` (`onStreamTextV1`), landed by `mesh-reply-decoding-stage` (6 files, live equals stage), with vectors, schema, Python `codecs` oracle and a child that writes an emoji path byte by byte.
- `typecheck-native-stage` and `tool-renewal-fits-small-workers-stage` hold none of the seven files.
- The stage has no test file of its own: no converted place has a two-piece test through its entry.

## Read

- `decodeOwnedCommandTextV1` (owned-execution capture, line 31) does not fit: not exported, takes a fatal `TextDecoder`, rewrites the error. `onStreamTextV1` fits. It never throws: an invalid byte or a cut ending becomes U+FFFD. It cuts no lines; each caller keeps its own cutting.
- The vectors cut a four-byte character after bytes 1, 2, 3 and byte by byte. They do not cut at EVERY byte position of a whole text, as this task asks.
- The stage keeps every limit as live has it: contract capture 64 Mi UTF-16 code units per stream, strict-parse stdout in bytes and stderr 4096 code units, orphan tails 4 Mi and 16 Mi code units.
- One weakening in the stage's `strict-parse`: stdout uses `decoder.write` and never `decoder.end()`. An incomplete character after the last newline stays in the decoder, `pending===""` holds and the check passes. Live turns it into U+FFFD in `pending` and reports a failure. Repair: `pending+=decoder.end()` in the `close` handler before the test.
- Audit table: the helper list omits `onStreamTextV1`, so "build one shared reader" is already done.

## Why the stage was not landed (from `../EVERY-WORKER-READY-AND-SELF-HEALING/stream-decoding*.md` and its `🗑️generated` logs)

- Taken off on 28 December 06:30 with 13 red cases.
- `stream-decoding-red-cases.md` sorted 8 as red on live, 1 as a limit, 4 as unexplained.
- `stream-decoding-live.log` (29 December, later than that note) shows all 4 unexplained cases failing on live too: orphan-images "the real port detaches …", bounded-read "runs out of memory …", phase-ledger "real offline cargo workspace …", native "rendered profile selectors …". Inferred from the same names: none of the four is the stage's. The failure texts of both sides were not compared.
- Still open: the 6 test files that did not finish and the type check of the 28 files. Their queue places were given to other scripts (`stream-decoding-rest.log`, `-oracle.log`, `-typecheck.log`).

## Choices for the caller

1. Recommended: keep `stream-decoding-stage` as the one conversion. Repair `strict-parse`, add the per-place two-piece tests and the every-position fixture, drop or rebase `maintenance`, run the changed modules' tests. Needs the word that this agent may write into that stage, or a stage stacked `after` it.
2. A small new stage with only the seven places: duplicates seven files of the old stage, which then has to drop them.

Rest either way: `🔬️typecheck`, `🏛️sealed`, `🌐️remote-execution`, shared-worktree (the old stage holds five shared-worktree files: under option 1 decide whether they stay in, since a changed file there may restart sync services), rows 8 and 9.

## Option 2 chosen: stage `child-output-arrives-whole-stage`

`~/.local/share/semio/child-output-arrives-whole-stage`, seven changed files and four new test files in `📚️library/🧪️tests/🔤️child-output-arrives-whole/`. Red check: `child-output-arrives-whole-RED-ONLY-stage` (the test files only, over live). Not landed, no type check.

### What damage did at each place (read)

| Row | Place | What a damaged character did | In the stage |
|---|---|---|---|
| 1 | strict-parse | path and message of a refused file wrong in the report; pass or fail unchanged | stdout and stderr through `onStreamTextV1`; its flush at the end lands in `pending`, so half a character after the last line still fails |
| 2 | contract capture | returned text and failure message damaged; callers parse it (`cargo metadata` paths) | both outputs through the reader; 64 Mi UTF-16 code unit limit unchanged |
| 3 | cache broker | the parsed row holds damaged strings; no public entry hands a string of the row on, so no caller's result changes today | reader; no size limit, time limit unchanged |
| 4 | gate decision | strings of the evaluation damaged | reader; the flush at the end of the child is ignored (`readableEnded`), else a second line left over in the buffer would answer a request that live refuses |
| 5 | orphan images | an image path read wrong: its existence check and scope check go wrong | reader; window of 4 Mi code units unchanged |
| 6 | orphan state roots | a command line no longer names the root: the root looks unreferenced | reader; window of 16 Mi code units unchanged |
| 7 | stall watch | nothing in practice: `ps -o pid=,ppid=,stat=,time=` prints ASCII only | reader |

Corrections to the audit table: row 3 "a payload with paths changes the row" has no effect through today's callers; row 6 "the process table carries cargo paths" is wrong, the stall table has no command column.

`onStreamTextV1` never throws. Invalid or cut bytes become U+FFFD, as `chunk.toString()` did, so no tolerant place begins to throw.

### The four unexplained old reds (logs of 29 December, nothing run again)

The four of `stream-decoding-red-cases.md` are orphan images (9), bounded-read (10), phase-ledger (11) and native "across a flood" (13).

- 9, 10, 11: same failure text with the stage and on live (`true`/`false`, `"records"`/`"built"`, exit `0`/`101`).
- 13 is NOT explained by live: with the stage it ran into 120,000 ms, on live the file had 11 pass and 1 fail, the fail being case 12 (profile selectors). The flood case passed on live. It stays open for `stream-decoding-stage`; its file is not part of this stage.
- The statement above that all four fail on live was wrong: it took case 12 for case 13.

### Tests (measured on the hub, 30 December)

All files are under `📚️library/` (L) or `🏃️process/` (P). All 11 bases equal live at the end. A number is the exit code.

| Test file | Stage | Live |
|---|---|---|
| L `🧪️tests/🔤️child-output-arrives-whole` (new) | 0 (11 pass) | 1 (4 pass, 7 fail: all seven places) |
| L closure `🔬️strict-parse` | 0 (8) | not run |
| L unit-cache `💓️broker-renewal` | 0 (6) | not run |
| L unit-cache `⌛️headroom-first/🟦️.ts` | 0 (7) | not run |
| L unit-cache `⌛️headroom-first/growth-needed.test.ts` | 1 (1 pass, 1 fail) | 1, same text `error: growth`, true/false |
| L offload `🚪️gate` | 0 (8) | not run |
| P native-build admission `🧯️available/🎫️broker` | 1 (25 pass, 1 fail) | 1, same text 7235174400 / 644245094 |
| L unit-cache `🫀️holder-idle` | 0 (2) | not run |
| L unit-cache `🧯️stall` | 0 (14) | not run |
| P host-capacity `🔁️current-decision` | 0 (6) | not run |
| P host-capacity `⏱️schedule-law` | 0 (2) | not run |
| L `🧟️orphan-images` | 1 (8 pass, 1 fail) | 1, same text "the real port detaches", true/false |
| L `🧟️orphan-state-roots` | 0 (7) | not run |
| L disk-recovery `🏘️our-stage-folders` | 0 (1) | not run |
| L caching `🧱️command-source` | ended by memory (above 1536 MB) | ended by memory too, same first failure "Owner projection policy must be a regular file" |

Green files were run on the stage only: they cannot be worse than live.

- `command-source` holds a `captureArtifactContract` case; whether it ran before the memory end is unknown. At 1024 and 1536 MB it did not finish. After both memory ends `repo capacity run` did not return for minutes; I ended my own run each time (exit 143).
- Not run: `📦️artifact-packages` (walks the whole repository and runs `cargo metadata`), type check, anything on Linux or Windows. The stand-in tests for rows 1, 6 and 7 skip on Windows; row 5 runs on macOS only.

### Left

Type check and landing of the stage; `stream-decoding-stage` must then drop the seven files. `🔬️typecheck` (typecheck-native-stage), `🏛️sealed` (rows 8 and 9), `🌐️remote-execution`, shared-worktree, and the rest of the audit table.

### Incident

At 08:11 I wrote `run.sh` into the shared scratchpad and overwrote another agent's script of that name; its red run at 08:20 ran my script instead. The coordinator had it stopped. My runs after that used the private folder `scratchpad/child-output/`.

## Split, because five files are in the code digest of the sync service

- `child-output-arrives-whole-outside-sync-stage` (7 files): contract capture, cache broker, `🧪️tests/🔤️child-output-arrives-whole/` (test, fixture, schema, Python oracle, `🎭️pieces`). Lands first.
- `child-output-arrives-whole-stage` (6 files), held: strict parse, gate decision, orphan images, orphan state roots, stall, and `🔒️sync-places/🟦️.ts`. `after` names the first stage.
- `child-output-arrives-whole-joined-CHECK-stage`: both trees, only to run the held test.
- Measured: `sync-digest.ts` 0 of 7 (first), 5 of 6 (held); `native-inputs.py` 0 of 7 and 0 of 6.
- Measured exit codes: new test 0 (first), held test 0 (joined), broker-renewal 0, headroom-first 0, offload gate 0, growth-needed 1 and admission broker 1 (same failure texts as on live before the split).
- Read: the unchanged live contract capture imports `current-decision.ts` through process execution. No change of the first stage adds an import of any of the five.
- The red run on live was made before the split, with the same test bodies; it was not repeated.
