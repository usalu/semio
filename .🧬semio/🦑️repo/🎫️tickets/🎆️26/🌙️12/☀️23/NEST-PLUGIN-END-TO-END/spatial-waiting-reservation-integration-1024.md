# Spatial waiting pins

A selected waiting copy now has a durable pin state keyed by part and copy. Pinning a mixed selection changes waiting copies and visible placements in the same guarded event. Unpin releases waiting reservations and keeps placed copies in position. Unpin All also clears reservations. Pin All covers displayed placements, so it leaves unrelated stock eligible for solving. Decreasing stock or deleting a kind removes invalidated reservations and captures their exact state for undo.

The active spatial run excludes waiting pins at startup, in both candidates, during restaging, and when accepting an output. A reserved copy can still be manually dragged. A committed drop transfers the explicit waiting pin to the new placement. Ordinary drops use the existing pin-on-drop option. Canceling keeps the copy reserved. A peer reservation change fences the pending drop and releases the active pointer hold. The waiting row, inspection panel, scene annotation, and report show the durable pin state in English and German.

## Verification

- The standalone fixture runner compiled the actual foundation, solid, and spatial crates and ran the new exclusion test against the existing boxes fixture. Excluding copies updated the live and best candidates, a batch with an unknown ID made no changes, and releasing reservations made both copies eligible again.
- The extracted Rust persistence planners and independent SQLite implementations passed the eleven shared copy-state cases and three quantity cases. The extracted create/delete checks passed their guard and restore cases. See [spatial schema verification](spatial-waiting-reservation.md).
- Extracted editor planners passed mixed pin, guarded drop, stale inventory and inverse checks using typed stand-ins and the actual copy-state successor. This verifies selection-to-event behavior outside the mounted editor.
- Rust parsed 159 spatial source files and the JSON parser accepted 327 spatial JSON files. The Nest-scoped whitespace check passed. Native editor regression tests cover mixed selections, atomic drop and undo, stale preview and pointer state, and drag cancellation. Those editor regressions did not execute.
- Managed test session 19424 selected the expected spatial test and stopped before compiling. Its disk guard reported 7.9 GiB available against an 8 GiB minimum after reclaiming zero bytes. The standalone engine result does not cover the authoring crate, store codecs, WASI, or mounted browser interactions.

## Delivery

The last browser component run stopped at the descriptor-emitter lane growth gate. Its source capture precedes these changes. Neither current-source mounted acceptance nor a fresh build for the GitHub Pages checkout has completed. Planar waiting reservation work remains separate and in progress.

The final source batch also rejects stale direct diffs that would place a reserved copy or remove its part. The actual spatial reservation validator passed six extracted checks. Production history replay re-evaluates guarded operations against its current projection before applying their deltas. The spatial Subset Sum fixture passed against the real Rust engine and the SQLite oracle, including live retarget, checkpoint restore and pin conflicts.
