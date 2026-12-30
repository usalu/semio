# Spatial inspector quantity conflicts

The current 3D inspector constructs both placement and reservation witnesses for part reductions, and a placement witness for container reductions. Container quantities have no reservation fields. Both constructors are used by the inspector command dispatch.

The shared `quantity-conflicts.json` fixture covers a newly placed part copy, a newly reserved part copy, and a new placement on a removed container copy. The Rust inspector regression dispatches each edit from an empty baseline and checks its admission against the baseline and the peer-modified head. The independent SQLite oracle compares the same affected row sets for each fixture case.

The SQLite oracle passed all three cases. The focused `repo test-rust` request did not return after more than two minutes and was cancelled; the host capacity gate delayed local tool admission, so the Rust regression remains unverified.
