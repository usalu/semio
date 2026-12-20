# CLI and serve crate source boundary

Read-only source review, 2026-12-20. To measure the CLI manifest scope with the Repo Limits command:

```sh
repo --language=en limits '🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml' --json
```

The Limits inventory selects a named manifest as a whole crate (`📚️library/🏗️build/🚧️limits/🟦️.ts:221-240`). Its closure reader evaluates entries and cfg sets with the compiler source counter but supplies `generated:()=>undefined` (`🚧️limits/🦀️crates/🟦️.ts:93-105`). Its result does not include deferred generated source admitted during the retained release and is not a substitute for that final gate. This audit did not execute the command.

The new `semio-framework-repo-serve-command` manifest is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/📦️packages/🦀️rust/Cargo.toml`, with library entry `../../🦀️.rs` and authored 3,600 active-line ceiling. The CLI manifest declares it as a path dependency at line 40. The actual source split and build verdict remain subject to the live files and retained compiler gate.

For original memory-incident attribution use [macOS application-memory incident](macos-application-memory-incident.md) and [Warden incident replay](dec20-warden-incident-replay.md). The available timed kernel query did not yield an event-time cause; current admission samples and guardrails do not identify a historical offending process.
