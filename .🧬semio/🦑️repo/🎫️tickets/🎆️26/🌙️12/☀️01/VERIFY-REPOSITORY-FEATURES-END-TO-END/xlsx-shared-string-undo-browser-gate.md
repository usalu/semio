# XLSX Shared-String Undo Browser Gate

The Strict and Transitional escaped shared-text replays now edit an existing physical shared-string cell, exercise Undo and Redo before Save, save the edited workbook, Undo after Save, capture the restored workbook, then Redo, Save and reopen. The oracle checks the exact restored `t="s"` cell and its pool index, unchanged workbook values and byte-identical sharedStrings.xml. It also compares unpacked parts before Undo and after Redo.

The new oracle rejected both inline-string substitution with the same displayed text and a changed string table in each profile. It accepted exact independently repacked workbooks. The prior six formula redo package checks, Office provenance audit, and Bun transpile check passed. The new browser journey itself awaits the fresh Office core and the retained Store source selection change.

The fresh Office iteration ended at descriptor final-link capacity after roughly 45 minutes. A supported standalone descriptor build was started to prepare a reusable, provenance-checked prerequisite. Native Store pending-preflight cancellation passed on seal `eeda34eecb21`. The current ZIP suite captured seal `4875fc1d3af5` and exited before running tests with an original nested build caller authority error.

The Python workbook oracles were restored in the ticket test workspace. The three official ECMA archives and the W3C XML schema matched their pinned digests. The three historical DCMI schemas returned HTTP 403, so full schema replay is still pending. [ECMA-376 downloads](https://ecma-international.org/publications-and-standards/standards/ecma-376/) [DCMI schema index](https://www.dublincore.org/schemas/xmls/)

The Undo oracle now also compares the physical cell XML across every worksheet. A change to an unrelated cell's style was incorrectly accepted before this change. Both profiles now reject that control and continue to accept independently repacked workbooks with identical cells.
