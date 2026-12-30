# Retained Add: reference validation tail

The synchronous composite `check` first validates hierarchy, node, primitive and material references. Its following texture, image, accessor, skin and animation segment now uses the same fixed-width cursor exposed only to testing consumers. Each cursor step checks at most one optional index or advances one phase, preserving authored order, first fault pointer, sparse index/value order and per-animation sampler-before-channel order. The earlier unbounded portions are untouched, so this is not complete Add validation.

A test-mounted editor owner binds the original Source and snapshot, charges one fixed frame and one unit of fuel per step, and can retire on cancellation. Its authored law uses original retained subloans with exactly the frame quote and one byte less, checks denial leaves the owner empty, rejects a different snapshot, and exercises cancellation and close. The editor FileWork Add gate remains unchanged.

The neutral fixture includes twelve glTF document cases covering valid references, each fixed reference field, sparse values, and first-fault order. The independent JS oracle and third-party AJV fixture schema passed all twelve. The six changed Rust files passed a syntax parser; the Rust lifecycle test has not been compiled or run. The mutation crate WASI preflight is advisory: 14 files, 169,104 bytes, 2,630 of 4,000 active lines. No native test was started.

Next: paid hierarchy and nested node, mesh, material and extension validation, preserving the existing check ordering and source ownership; then the binary and mutation stages described in `retained-add-destination.md`. This tail must not be used as evidence that the whole source is valid.
