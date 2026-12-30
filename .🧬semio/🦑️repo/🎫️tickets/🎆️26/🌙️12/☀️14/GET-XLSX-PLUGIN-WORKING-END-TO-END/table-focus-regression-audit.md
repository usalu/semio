# Lost delayed-focus protection

The earlier `browser-pending-focus-interruption.md` records 30 passing mounted tests and states that a newer pointer pick clears both `focusCellRef` and `focusRowRef` as well as `pendingPickRef`. Current `🗣️Interpreter/🧱️node-tree/🟦️.tsx::pickAt` clears only `pendingPickRef.current`; its pointer handler calls `pickAt`, and no pointer path in that source clears the two focus refs. The existing effects still act on those refs when the delayed row/cell mounts, so an older pending keyboard destination can again take focus after a newer pointer pick. This is a confirmed source regression against the prior recorded behavior; it was not rerun here.

The prior neutral `🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks/pending-interruption.json` and schema remain, but the current `🗣️Interpreter/🧪️tests/📊️table-picks/🟦️.tsx` no longer imports or exercises that fixture. Restore its mounted cell and row interruption assertions alongside the two focus-ref cancellations, then rerun the focused suite. The newer test `orders a table pointer after a pending shell paste turn` remains and exercises the held-controls barrier; this audit found no specific lost held-controls behavior. A numerical 29-versus-30 comparison alone cannot establish equal suite composition.

No product edits or tests were made during this audit.
