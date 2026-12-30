# Bounded PSD resource copy

29 December 2026, 22:19 UTC. Successor work after the sealed React release source cut.

The PSD/PSB resource plan retains borrowed bytes and validates framing at the established point, ahead of the layer and composite sections. The plan reports exact record, name-byte and data-byte counts. The decoder now uses those counts for its work limit and starts the resource copies on its first step. A record header consumes one unit, and each name or payload byte consumes one unit. The current record stays private until all its name and payload bytes have been copied. It then moves into the document without further byte copies. Cancelling a partial read clears private and completed resource ownership, and an unfinished or cancelled document cannot finish.

The decoder performs fallible table and buffer reservations once per resource. These are batch codec allocations. The mounted job still needs reservation admission, published retained-byte deltas, and funded retirement for partially constructed resources. A retained PSD transfer must also step layer planning, projection and final assembly.

The independent `struct` oracle matched 16 shared PSD/PSB record cases (`20261229T221437056Z-98309-n2lc79`). SQLite independently calculated six valid cases' one-unit publication turns, including two records at turns 3 and 10 (`20261229T221935042Z-70367-wdl48y`). A matching Rust test uses the same shared cases to exercise real stepped copy, publication, cancellation and composite parity. The focused native copy run `20261229T221506120Z-5218-g3wxc6` passed all 21 tests after memory admission, including exact resource-budget boundaries and the unrelated real PackBits/Inflater laws. Git whitespace validation passed (`20261229T221811677Z-49402-xydbxz`). The released snapshot in the active repository process does not include these successor edits.


## Logical turn quote prerequisite

The real `ResourceRead` now quotes the next turn's table entries, requested name and payload reservations, copied bytes, work units and publication readiness before it mutates state. The existing batch copy uses the same quote. Zero is inert only for `resource_turn_demand(0)` and the internal `ResourceRead::copy(..., 0)`; `PsdDecoder::step(0)` retains its existing effective budget of one. `PsdDecoder::resource_turn_demand` exposes the quote while the decoder retains the exact validated input. These fields describe logical reservation requests; allocator over-allocation, actual retained capacity, funding receipts, and retirement remain outside this quote. It is not a funded mounted adapter.

The neutral CSV covers zero, partial and complete initial turns; a Rust law also covers a partial continuation with no further reservations. The independent Lodash accounting test passed (20261229T231500017Z-84444-wttdeo). The Rust laws are authored but uncompiled/unrun; no Cargo was started by this worker. A genuine adapter still needs original effect funding, actual-capacity accounting, cancellation and controlled retirement of partial resource tables and subsequent decoder-owned state.

Root native validation of the successor demand quote finished successfully. The focused real decoder, PackBits and Inflater harness passed 23/23 tests in `20261229T231541436Z-85866-7wzucd`.
