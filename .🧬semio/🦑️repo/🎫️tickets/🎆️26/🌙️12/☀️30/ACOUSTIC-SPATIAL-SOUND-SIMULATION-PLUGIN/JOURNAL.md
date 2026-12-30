# Acoustic shared-state domain

The Rust journal defines immutable scene transitions as revision-checked commands and events. Every accepted event advances a JSON-safe integer revision exactly once. Stable source and receiver IDs identify edits; additions reject duplicates and removals or edits reject unknown IDs. Every candidate passes the simulation scene validator, including bounds, unique IDs, source–receiver separation, finite values and nonempty source and receiver lists. Shrinking a room does not move points: it rejects a change that would leave any point outside.

The JSON schema defines the transport-neutral command and event vocabulary; the shared fixture covers material, source and receiver changes. Rust unit tests exercise replay, stale and noncontiguous revisions, stable IDs, invalid changes and overflow. Ajv independently validates the fixture against the schema. A Rust integration test reads the same fixture using a test-only JSON library; direct rustc unit tests require no runtime dependencies.

This domain defines neither transport nor persistence. Storage must durably append an accepted event atomically against the expected revision, and apply committed events in order.

Direct `rustc --test` passed three journal unit tests. Ajv validated the shared commands, events and initial scene. The standalone Cargo fixture-reader test was cancelled while waiting for host memory; the direct fixture oracle covers this replay. The browser projector can use the fixture's explicit initial scene and commands for a shared replay oracle.

A separate Rust harness generated directly from the JSON fixture passed along with all three unit tests (4/4) using rustc, without runtime dependencies. The standalone Cargo fixture-reader integration test did not run.

The retained journal-oracle.mjs regenerates the dependency-free fixture oracle; its generated Rust and executable have been cleaned. The pending Cargo request was cancelled before it started and its target was cleaned.

Room events include revision-checked temperature changes and explicit validated scene replacement for imports. Temperature is constrained to -20–50 °C.
