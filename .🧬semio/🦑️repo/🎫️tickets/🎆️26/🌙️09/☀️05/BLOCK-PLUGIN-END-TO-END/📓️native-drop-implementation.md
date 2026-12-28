# Native WGPU picker drop

The picker port retains the fileDropPick affordance. A native drop arms its owner and command, then binds the resulting operation and generation before immediate effects are processed. Operation provenance travels with immediate and deferred host effects; a matching original-media loan consumes the path through the existing native paged transfer. The host validates the mounted document and selected filename before streaming.

Superseded paths are tombstoned and same-owner transports cancelled. Tombstones survive held effects until the owner unmounts and are capped at 1,024 per owner; a localized notice asks the user to reopen the document if this limit is reached. The WGPU browser picker-only path remains fail-closed and releases its token.

Verification: the ticket’s light Python source checks pass, and nightly rustc parse-only passes all 14 changed Rust files. Rust tests were added for picker-port distinction, canonical receipt parsing, and drop owner, generation, supersession, duplicate consumption, and cap. The Rust tests and a live native drop journey have not been run; parse-only is not type checking.

An extracted-live Rust harness now compiles and executes the current loan parser and drop-ledger methods against the independent `🧫️native-drop-ledger.json` fixture. It passes exact owner/operation/generation matching, effect filtering, supersession, active-task cancellation, failed operation, single path consumption, another owner’s isolation, and the 1,024-entry refusal. The harness uses minimal stand-ins for surrounding framework types and removes its generated source and executable; it does not compile the full Shell or establish a mounted native end-to-end drop.
