# Planar editor waiting reservations

Waiting copy pin and unpin emit guarded atomic copy-state events with captured part and stock sources. Explicit placement consumes a waiting reservation into a pinned placement; implicit next-copy placement skips reservations. Unplace, clear and transforms use the same guarded state transitions. Inspector and artifact tree expose localized waiting pin state.

The planar run applies persisted exclusions in batches on build, rebind and problem replacement. It preserves run-local exclusions and permits explicitly held reservations as live obstacles while excluding them from accepted results. Cancellation restores exclusion; peer copy-state changes revoke stale gestures until release. Cached preview and paint paths suppress reserved copies except the revision-fenced run view’s explicit held-reservation list.

Focused Rust tests were added for pin/unpin and stale inventory, solver reservation release and rebind, held reservation cancellation, peer pin revocation, and stale preview rendering. Existing mutation assertion fixtures were adapted for the copy-state event. The drag pin race fixture now expects a stale gesture to be cancelled after a peer pin.

Validation: the official repo test-rust ingress refused to start a new lane with 6.1 GiB free against its 8 GiB floor (exit 75), after its reclamation steps. The pinned nightly and stable rustfmt components were unavailable. The root agent ran a stable AST audit of changed sources and independently executed planar engine unit tests; see the parent ticket record for the precise scope and results.

Retained drag and turn gestures capture fixed-size geometry-only source digests at pointer-down. Selected part geometry and the source and actual destination stock geometry must match during the gesture; metadata and quantity changes remain compatible. This captures candidate destination digests for every stock row, which needs large-inventory responsiveness measurement.
