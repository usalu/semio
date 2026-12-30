# Rust drift repair: steps, "off", damaged lines

## Step bound and the 5 seconds
Policy values in `⚙️engine/🧬️schema/🔣️.json`: `driftStepReadBytes` 262144, `driftStepMilliseconds` 1000, `driftOffSteps` 1, `driftOffMilliseconds` 5000.
One step is at most one read of `driftStepReadBytes` (a part of a journal segment, or a part of one file of the tree) or one path. The off switch and the stop are asked before every step, so after "off" at most the running step ends. The wait is that step plus the rest of the daemon turn. A 256 KiB read ends within 5 s down to about 52 KiB/s (rest of the turn not counted); below that read speed the 5 s no longer hold.

## Not bounded by the step
`save_state`, `requeue`, the listing and `stat` of all segments when a check begins. The paths to walk are no longer collected (a cursor takes the next one) and the repair copies a large file to `lost/` one part a step (`SlicedCopy`); the compare sweep still copies a file at once (`keep_lost`). The snapshot needed for a compacted journal is read on its own thread.

## Kept damaged line
A line that a quarantine file keeps is skipped by the reader, and only the complete events inside it are salvaged. Nothing shows that the damaged part was never published, so the repair counts it as incomplete (`damaged-line`). A person who saw the stop says yes (`--yes <id>`), which records the sha256 of the line; the next plan is shown and needs a second yes. TypeScript has no such check yet.

## `save_state`: in parts, not as a log
Taken: parts. The loop copies the state (the snapshot), a thread encodes and writes it, and the job that needs it on disk asks again in later turns (`Replica::save_part`). The replica holds the one save slot, so the daemon's periodic save and a repair never write the checkpoint at once (before, a repair could write while the periodic save ran).
Why not a log: `state.wal` can be read back, but writing it needs to know every changed row, and the files table and the manifest are changed directly in many places. One missed place would load a wrong state without a sign.
Waits in parts: the drop of a rebuild (marker stays `clear` until the emptied state is written; a restart drops again) and its end (the ledger takes the rows of the written state). A cancel no longer writes itself: it marks the state unsaved for the periodic save.
Still on the loop: the durability barrier and the copy of the tables (estimated 1–2 s on the full repository, not measured), `requeue`, the save at open after a recovery or a `clear` marker, and the save at stop. If the measured copy is near 5 s, the copy has to be cut or the log built after all.
