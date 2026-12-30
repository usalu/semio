# Fresh saved reconstruction — SHA-256 9abce65340695b128b190268a78b306e9a8340298fe58e6a1326cf94b85ba912

The coordinator supplied the actual saved archive T/🗑️generated/28/fresh-archive-capture-0324/current-reconstruction.semio-archive, produced by the 36-photo browser journey on core fd50…. This audit read that file; no production code, persisted record, browser or guest was changed. Its SHA-256 is 9abce65340695b128b190268a78b306e9a8340298fe58e6a1326cf94b85ba912, extent 8,349,011 bytes. Parent Pack is 667 bytes, SPR is 8,348,336 bytes, members zero.

## Independent framing and head

T/🧪️archive-head-inspect.mjs, run through repo tools exec --light bun, verified every record's CRC32C and frame length echo. Its record kinds are 1:1, 3:4, 4:2, 12:1, 65:1. The source constants assign 65 (0x41) to composition, 0x43 to transition, 0x42 to conflict, 0x45 to viewer, and 0x46 to head. Thus this exact capture has **no persisted head**; there is no head snapshot, head binding or head validity to verify, and no existing head can skip either edit. It has no transition, conflict or viewer record. The parser checks framing, not typed snapshot decoding or full semantic correctness.

## Forward operations

The independent, ticket-owned T/🧪️fresh-history-shapes.mjs rechecks the exact SHA/extent and per-frame CRC/length, parses the archive and v2 edit headers, then counts explicit forward operation payload boundaries without dumping content. Both edit line tags are absent and both backwards-section counts are zero.

| Edit | Frame bytes | Forward ops | Forward payload bytes | Payloads starting with appendContent prefix |
| --- | ---: | ---: | ---: | ---: |
| 1 | 655,456 | 144 | 650,892 | 36 |
| 2 | 7,685,544 | 130 | 7,680,510 | 77 |

The first payloads also have 36 commitReconstruction, one createStream and 35 addStreamFrame prefixes. The append count checks the binary operation prefix (a field-count byte followed by the length 13 and appendContent bytes) at the beginning of each individual forward payload; it is stronger than an arbitrary substring scan but is not a full independently typed mutation decoder. The second edit's other operation types were not classified. The reader does not parse metadata after the forward/backwards boundary; it is not a replacement for the authoritative history decoder.

The older exact 8,154,128-byte SHA-256 2385f0cd2c61548262012fd8823ee26137164fd9af0fc9603a72af3ab5c13f9e headless control, parsed by the same reader, has 144 and 125 forwards and 36 and 73 appendContent prefixes. Unlike the new file it has two transition records; their effect on its applied selection cannot be inferred merely from counts. Its 240-second failure is separate runtime evidence.

## Does this take cold append replay?

For the fresh capture, the inspected source fold marks edits active unless quarantined or changed by a transition, then at the trunk tip includes active uncommitted edits whose line is absent. With no transition, conflict or viewer records and both line tags absent, the format/source combination selects both edits, assuming successful authoritative decoding and validation. There is no head-covered prefix. The mounted initializer's native fold reads each selected edit's forwards through owners.replay_preparation; the inspected Remodel registration uses ColdMutationApplyFactory. The expected route therefore reaches these append-content forwards and the cold semantic path, rather than a saved-head shortcut. This is a source-derived conclusion and is conditional on the built component matching the relevant source and the actual decoder accepting the operations.

The available browser trace has only the outer AwaitingMembers / replacement Initializing state; it does not identify a specific mutation or prove that the 60-second run had already executed an append when the deadline elapsed. The framing reader has not fully decoded the mutation variants or verified all commit-chain semantics. Neither the work counter nor these counts proves that append clone amplification dominates wall time, or that the current single-append fast path was in the tested core. A source-matched instrumented initializer or profiler and a typed payload decode remain necessary for that conclusion.

The independent head and shapes commands both exited zero. No native compile or browser run was performed for this audit.

The independent sibling [autosave head audit](📓️28-autosave-head-audit.md) confirms the headless shape and documents why R may either decline the head seal or select a smaller headless pair under its 8,388,576-byte bound. The actual capture branch and headed size were not measured; this archive alone cannot distinguish them.
