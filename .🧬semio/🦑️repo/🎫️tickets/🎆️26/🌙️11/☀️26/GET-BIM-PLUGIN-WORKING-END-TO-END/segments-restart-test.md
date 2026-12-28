# 🧩 The restart test of the admission memo segments: two files are missing

For the author on g1-m15. The ticket is a guess: this machine worked on it at the same time; the journal names no ticket.

## What is measured (27 December)

| Time | What |
|---|---|
| 15:48:27 | g1-m15 sends `🧪️tests/🟦️.ts` (44c7f667) |
| 15:53:57 to 15:53:59 | g1-m15 sends `🟦️.ts` (2e8bd5de), `🧪️tests/🟦️.ts` (ef47b68f), `🧬️schema/🔣️.json` (bd254251) |
| 15:55:31 to 15:55:50 | on g1-m15 all three files have their old content again (0b3b4c52, b1514fec, 6e96d3a8) |
| 17:15 | the shared version still has the three new files |

All files are in `📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧩️segments/`.

The new test reads `./restart.json` and `./restart.schema.json`. No journal has ever named them, they were never in git, and no machine that answers has them (g1-m03 refuses reads). So the test cannot load.

## What is not known

Who put the three files back on g1-m15: the author, a tool or the file sync. No record of it was read.

## What the author decides

1. **The change is meant to stay:** save the two missing files, and send the three files again from the shared version, not from the old content now on g1-m15.
2. **The change was withdrawn:** say so, then the three files go back to their old content for everybody. Putting the old content back locally does not do that by itself.

The test needs these fields: `name`, `first`, `duplicate`, `changed`, `segmentsBefore`, `segmentsAfter`. Nobody should invent the values: they are the test's expectation.

## Resolution on 28 December

The active release captured the same restart test as the live tree, SHA-256 `ef47b68f566da17dc5a1382d5e539e01fb4c1885f90375f74201ab3dd6f0b145`. A bounded scan of 11,012 TypeScript files in the captured repo and process scopes found exactly the two missing imports in this test (receipt `20261228T011926748Z-80101-tv6dxr`). The dormant header-only deduplication code had also returned to the live tree.

The repaired contract requires an interrupted segment to remain ineligible for replay and a fresh writer to publish the owner again. Its neutral fixture and schema are beside the existing test. Ajv validates the fixture, and SQLite independently chooses the most recent version. The old implementation reproduced the issue in `20261228T012105287Z-88693-qio4l2`. The appender now keeps fingerprints only within a continuously held scope and writes the usual complete segment format. It preserves bounded packing, cancellation and repeated work elimination for the same holder. The expanded four-suite run passed all 15 tests (`20261228T012135018Z-91585-0enwkv`). The subsequent live audit found zero missing imports across the same 11,012 files (`20261228T012202232Z-94145-foj455`).

The current release was allowed to continue from its immutable cut. The changed importer and its fixtures are available for an official source refresh if the planner reaches the old missing edge. This fix changes no retention limit and performs no additional scans of old segment payloads.

The subsequent peer read found the corrected test and writer on g1-m02 but could not read the newly authored standalone fixture (receipt `20261228T013213562Z-71378-hiulz9`). The recovery vector now lives in the existing `incremental.json` and its matching definition lives in the existing segment schema. The test imports existing paths and the two redundant local files were removed. All 15 tests passed again after consolidation (`20261228T013316016Z-78609-jbcvq4`).

A follow-up read on g1-m02 found byte-identical copies of the test, consolidated incremental fixture and segment schema (receipt `20261228T014402738Z-83540-tzkr0k`).
