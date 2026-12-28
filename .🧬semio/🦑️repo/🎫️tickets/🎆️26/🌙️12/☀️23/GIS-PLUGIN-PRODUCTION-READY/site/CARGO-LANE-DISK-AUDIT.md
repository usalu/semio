# Cargo lane disk ownership audit

The normal Cargo lane owner automatically settles pool bounds on acquisition and release. It preserves live and requested lanes, and admission can wait or refuse when sufficient capacity cannot be made. Under host free-space pressure it claims idle lanes individually and evicts least recently used lanes until the free-space gate is met. Whole-lane eviction retains lanes with unresolved receipt custody, links, unreadable entries, or exceeded scan bounds. Receipt retention publishes and verifies owned receipts before release.

A fixed funded compiler child image cannot be regrown in place; the owner diagnostic says a larger compiler image must be funded anew while idle. The observed 5 GiB free in the compiler image alone does not establish a need for intervention. An admission refusal or unresolved-custody diagnostic is an actionable signal.

`repo cache --help` states that Cargo areas are reported but managed by their owners rather than collected by `repo cache gc`. `repo cache clear` clears the selected tool task cache. No public scoped Cargo lane eviction command was found in the inspected help and owner call sites.

Sources:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs`, especially lines 700, 789–851, 909–1023, 1338–1605.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`, lines 333–351.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`, line 275.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts`, especially pool planning and trimming.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🔌️real/🟦️.ts`, `noLaneImageDetailV1`.

This audit was read-only; no build or deletion was performed.
