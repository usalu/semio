# Retained input capture extraction

The session capture owner moved to the independent `semio-s-artifact-energy-model-session-capture` Rust crate under `📸️capture`. The original retained-input module remains mounted until the coordinator integrates the crate, manifest and workspace graph in one batch. The census and incremental model capture remain bounded, and the original construction helper is shared with the session. Capture fields are private; five capture laws moved with the owner, including model equivalence, admission limits, one-record/character/item progress, the source guard and incremental model retirement. The limit fixture and its JSON schema state the neutral contract and are parsed with serde_json.

During cancellation, a pending capture construction admission can retain state. The extracted owner exposes its demand and close step; the session must close this admission before consuming the partial captured model. `finish` asserts that it is empty. The coordinator received exact integration ordering.

Validation: `repo limits` passed for the new Rust source. The full crate tests require workspace integration and host memory; the formatter check could not run because `repo format` selected an unprovisioned prettier for the Rust file (blocker g1-m15-699). The crate manifest's workspace path resolves to the model workspace, and generated paths stay below 256 bytes on this host.

The coordinator integrated the package and close ordering. The focused five-law `repo test-rust` request was accepted and remains queued for host memory; no test verdict is available. The host reported approximately 2.8 GB available and three 4.9 GB Cargo requests ahead.
