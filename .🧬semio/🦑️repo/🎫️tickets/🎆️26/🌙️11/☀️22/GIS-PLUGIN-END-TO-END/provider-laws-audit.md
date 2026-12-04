# Drawing and Value provider law static audit

Both standalone `original-ordinal` Cargo targets point to existing test files, and both `include_str!` fixture paths resolve. The Drawing `pack` import resolves through its `semio-framework-pack` dependency, whose library name is `pack`. The request uses sealed nonempty pages, a valid identity and an unexpired time; no definite admission or Rust type failure was established by static inspection.

Both tests guard the zero-item denial assertion with `if let Ok(...)` around `with_source_effect`. An error skips all denial checks and still permits the test to pass, so a passing result does not establish that the denied turn was exercised. The checks also do not independently deny copy, capacity, release, or depth grants. These are test conformance gaps, not evidence of a provider defect.

No build or tests were run in this audit; the active V4 lane was preserved.

## Test-only denial assertion

Both tests now require one admitted zero-item source-effect invocation before the first open step, while the request is retained and the operation is nonterminal. They assert a completed zero-progress receipt, no heap activity, unchanged demand, and a still-nonterminal owner. The former conditional check inside the cleanup loop was removed; funded cleanup remains unchanged. This placement matters because a successful `take_ready` marks the open terminal before cleanup. Static inspection confirmed that the grant-admission predicate rejects zero items and the fixture reports an unrun effect as `Err`.

A lightweight source check confirmed placement, removal of the silent branch, and preservation of funded cleanup in both files. The Rust targets were not built or run while V4 occupies the heavy lane.
