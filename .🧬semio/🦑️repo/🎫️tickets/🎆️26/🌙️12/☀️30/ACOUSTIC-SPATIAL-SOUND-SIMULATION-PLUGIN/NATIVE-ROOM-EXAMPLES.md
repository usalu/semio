# Native room examples

The native Room editor exposes three portable snapshot documents through the standard example catalogue. Their dimensions and uniform surface absorption coefficients match Studio's small treated studio, speech / classroom, and reflective hall presets. Each contains one source and one listener at distinct positions.

The shared JSON fixtures are checked against the scene schema with Ajv, the Studio domain validator, and simulation. The native integration test checks the registered IDs and validates JSON decoding plus DSL and Pack round trips. Independent REPL validation passed all three scene schemas and domain checks and produced one source-listener pair with six positive reverberation times per scene. Rust compilation was not started because existing Cargo sessions are queued for memory. The repo test-file request remained queued and was cancelled; no suite-runner result was produced.
