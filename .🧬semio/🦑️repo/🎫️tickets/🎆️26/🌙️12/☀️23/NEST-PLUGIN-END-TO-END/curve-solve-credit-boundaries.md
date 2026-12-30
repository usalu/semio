# Curve solve credit boundaries

The hosted 2D Curve run previously advanced up to eight placements while consuming one scheduler fuel unit and without checking cancellation or the deadline between placements. It now checks those conditions before each placement and consumes one fuel unit per placement. The existing publication cadence and placement algorithm remain unchanged.

A focused Rust test checks immediate yield, a three-credit interruption, resumption, completion, and equality with the batch result. The shared linear progress fixture and its SQLite oracle continue to cover placement counts; the focused extracted-method probe passed against the real linear engine and a SQLite credit oracle. The native test-file runner remained queued and was cancelled. The probe uses a fake mutation codec; it does not exercise hosted scheduling.

A mode transition's original anchor witness is not exposed by the current revalidation request; it carries identity, head, provisional mutations and instance owner but no original frame witness. This change does not enable active Fill.

Each scheduler fuel unit is charged immediately before one `LinearSolve::advance(1)` call. One such call processes one authored element; its internal segment-tree search is not separately metered and may take logarithmic work. Zero fuel, deadline expiry, or cancellation stops before another element.
