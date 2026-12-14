# Rust Compiler Configuration Query Admission

The observed `repo tools exec --light rustc -- --print cfg --target wasm32-wasip2` falls through to the Cargo owner’s default `cargo` capacity request. The registry only has prefix rules for rustc identity queries.

Native admission is implemented in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-registry/⌨️command/🚦️admission/🦀️.rs` (`admitted_here`, `declared_request`, `rule_of`); TypeScript admission is independently implemented in `🧰️framework/🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts` (`runToolV1`). Both also handle registered rustup delegation. Rules in `🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json` match argument prefixes, so adding a `--print cfg` light-exempt prefix would also exempt arbitrary trailing compiler operands and is unsafe.

A safe fix needs a schema-authored, exact grammar shared by both implementations, with neutral vectors for accepted and refused forms. At minimum exclude extra operands, output options, response files, options masquerading as target values, path-based target specifications and shell-like injected values; cover direct and rustup-delegated invocations and the Windows native-toolchain path. Verify accepted forms against the actual rustc parser independently and verify refusal retains Cargo admission. The existing fixture and SQLite oracle are in `🧰️framework/🔨️modules/🏃️process/🧰️tools/🧪️tests/🏃️run/🟦️.ts` and `../🧫️fixtures/🎟️capacity.json`.

No classifier change was made: the security-sensitive exemption crosses independent implementations and Windows custody, and prefix-only registry changes cannot enforce the requested boundary. Existing identity queries remain as authored.
