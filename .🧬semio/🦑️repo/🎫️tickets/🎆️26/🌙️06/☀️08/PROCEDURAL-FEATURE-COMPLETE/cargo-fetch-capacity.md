# Cargo fetch capacity admission

The runner sized registered Cargo fetch 20261226T222553141Z-44366-ymi6i6 through the compiler path and requested 7,253 MiB. Cargo fetch had no rule in the shared tool registry.

The registry at `🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json` now selects the existing metered `tool-query:script` class only when Cargo's first argument is `fetch`. The host policy declares a fixed query request of 512 MiB, one CPU and batch priority; the native fixed-tool policy and fallback gate size and admit that request under the normal host checks. Build and check commands use the compiler class. Cargo fetch with leading global options also uses the generic Cargo class. Existing Cargo authority governs the executable, network, lock, and preparation.

The TypeScript registered-tool admission test failed before the rule and passed afterwards: 1 test, 16 assertions, schema-validated vectors and a SQLite oracle (run 20261226T234158136Z-80916-09elro). A native Rust parity test consumes the same vectors and registry; it was not run because no heavy native build was authorized. The existing queued request cannot be resized after admission and would require its owner to stop it and reissue after the updated native tool is promoted. The owner’s fetch exited on its own.
