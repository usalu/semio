# Process Reconnect Witness

The reconnect journey records four editor-bound checkpoints: initial, offline, caught-up, and after-reconnect. During the bounded transport outage A remains at the baseline while B adds one uniquely identified Cut step. After reconnect both views expose that same step; A then adds another uniquely identified Cut step observed on both views. The original seven-stage edit witness remains unchanged. The journey records Hub head pairs for both author edits.

The language-neutral reconnect cases are validated with Ajv and checked against an independent SQLite query. The focused Bun run on the Process and framework reconnect fixtures passed: 3 tests, 31 assertions. Before implementation the Process test failed because the reconnect transition export was absent. The mounted two-client journey was not run by this work; it requires the existing controller and Hub.

The typed reconnect path now requires a numeric baseline Hub sequence and waits for B’s sequence to advance before the outage callback returns, then waits for A’s subsequent sequence to advance. Generic reconnect without a witness retains optional Hub evidence. The Process matrix pins `process.addStep` as a command and the witness path refuses a different pin. Focused validation passed 6 tests and 44 assertions, including cancellation, Ajv fixture validation and an independent SQLite sequence oracle.

The offline witness now receives the transport deadline signal for scope probes, product observations and receipt recording. Typed initial convergence no longer depends on equality of generic window text; A’s own text remains the responsiveness baseline. The generic journey retains its original equality check. Focused validation repeated successfully: 6 tests, 44 assertions.
