# Capacity Ledger Boundary Audit

The reported row is `~/Library/Caches/semio/host-capacity/grants/voNX4phNQC46YJdm39Fa2g.json`. At 00:06 UTC it was a regular single-link file on the same device as the ledger, owned by uid 501. It describes active interactive-service grant PID 32238 (`root:dev mcp stdio`); do not remove it.

The ledger opens a row and fstats its descriptor in `filesystem/📝️workspace/🦀️.rs:440-447`. A live capacity handle publishes with staged JSON and rename (`host-capacity/🎫️gate/📖️status/🟦️.ts:92-103`, `🎫️gate/🟦️.ts:693`), including heartbeat updates. Rename after open and before fstat can leave the old open inode with link count zero, which is currently reported as Boundary. This is a plausible race, not a reconstruction of the past descriptor state.

The ledger reader passes no selected device and maps Busy or Conflict, but not Boundary, to WouldBlock (`🎫️gate/📋️rows/🦀️.rs:104-117`). A sound repair must distinguish an unlinked descriptor whose path disappeared or now names another verified identity from a persistent directory, symlink, hardlink, or wrong-volume object, then use bounded retry only for the former. Existing filesystem ownership tests are in `filesystem/📝️workspace/🧪️tests/🦀️.rs`; a deterministic after-open replacement seam and hardlink and retry-exhaustion tests are needed.

The file now passes the visible checks. The supported narrow operational retry is ordinary gated `repo cargo`; do not bypass the governor or edit the live ledger.
