# Mixed sparse insertion and removal for XLSX rows

The staged sparse XML merge handles insertions and removals through one physical traversal of the private row. Edits refer to the unmodified original indices. An insertion may occupy the same gap where the original cell is removed, with the insertion ordered first. The merge reserves exact output and retirement backing before detaching the private row. It moves the removed cell into the native retirement path and preserves the payload identities and ordering of surviving cells and foreign XML siblings.

Clearing every original child installs an empty vector without allocating output backing. Cancellation before installation retains each child in the original cursor, private output, or removal backing until the corresponding retirement action. Cancellation before detachment leaves the private row intact. The insertion-only entry points use the same engine for sheetData and for callers that only add cells.

## Verification

Run `20261213T134313068Z-35998-cmr04k` passed eight transfer tests and six ordering tests. SQLite independently reproduced all six insertion-only cases and all five mixed edit cases. The native allocator and original-vector admission and extraction method bodies are mounted. The fixture models Store effects and controlled-retirement completion.

The mixed regression inserts B4 and D4, removes C4, and preserves both foreign siblings and the E4 payload identity. The all-cleared regression measures one nonzero retirement allocation and zero output backing. The cancellation law checks 14 successive cut points and accounts for every original and authored payload that was handed off, plus every reserved backing. The tests do not establish native cancellation timing or complete editor behavior.

## Remaining integration

The containing worksheet owner must connect the mixed stream to the row grouping planner and own the authored insertion backlog. It must choose removal only after proving an occupied cell is unstyled and the requested value is empty. Styled cells need their styled blank author path. The current private copy still needs complete mixed-row and missing-row integration, production Store registration and registered verification of paste, undo, redo, cancellation and archive reopen.

[Reproducer](🗑️generated/store-array-sparse-insert/verify.py) · [Worksheet row grouping](store-array-sparse-batch-dec13.md)
