# Grid3D Ledger Verification

The shared `🀄️wfc/🧪️tests/🧫️fill-delta/🔣️.json` vectors all passed an isolated `rustc` harness containing the actual Grid3D ledger and fold source. The harness compared tick kind, revisions, changed and removed cells, decided counts, trace length, admission, and folded state. It did not exercise JSON serialization, job scheduling, or the full crate integration.

The Grid3D fill unit suite is compiled in a separate test crate. Its `decided_for_laws` method must therefore be public and present in a dependency build; it now matches the hidden public test hook in the sibling fills. Snapshot and rule fields, direction variants, ledger methods, fold fields, and fixture paths used by the tests were checked against their definitions. Full suite compilation and execution remain for the parent build.

The ticket-local `check-grid-fill-vectors.py` now streams both current ledger and fold implementations into `rustc` without copying source into the ticket. All 14 applicable Grid2D ticks and all 17 Grid3D ticks pass. The generated harness stubs wire payloads and does not check serialization or scheduling. Set `RUSTC` if the intended compiler is not on PATH.
