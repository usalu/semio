# Compact Cargo profile arguments

The browser-module spatial producer exceeded the closed 512-argument planner because every profile selector occupied two arguments. The TypeScript and Rust profile owners now emit each selector as one `--config=<selector>` argument before the opaque `--` tail. Existing writer/configuration selectors remain unchanged. The planner bound remains 512, and the 4096-byte argument check includes the added prefix. Existing TypeScript and Rust configuration readers already recognize both forms.

The neutral `selector-arguments.json` fixture exercises exact ordering, a preserved split configuration, Unicode and an opaque tail. The independent TOML parser checks the selector values and SQLite/Ajv validate count and schema; boundary tests check the rendered UTF-8 argument size. Cargo's pinned nightly successfully accepted `--config=profile.prototype.opt-level="s" locate-project` without compilation.

Validation: the focused Cargo argument suite passed 8/8; the prepared renderer suite passed 8/8, including the previously failing real spatial producer. The broader profile suite had 33 passes and three unrelated existing failures: stale sourcing workspace inventory, an independently changed native compiler input port, and a missing dashboard journey manifest. Its compact selector and actor witness checks passed. Both changed Rust files passed pinned rustc parser-only checks; Rust test compilation/execution remains unverified to avoid competing with active browser production.

Changed paths:

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🎚️mode/⚙️cargo/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🎚️mode/⚙️cargo/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🎚️mode/⚙️cargo/🧪️tests/selector-arguments.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/🦀️rust/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/📥️consumption/🟦️.ts`

## Profile suite fixture reconciliation

The three broader-suite failures were stale neutral corpus entries: the live authored constraint policy includes the actual sourcing workspace; the dashboard journey workspace moved under `🤖️journey-driver`; and retry extraction moved compiler input construction into `withRepositoryCargoArtifactPlanOnceV1`. Updated the neutral corpus to include the workspace and current path, and assert both the public retry wrapper's call to the one-attempt function and the one-attempt function's compiler-input call. No production code was changed. The full consumption suite then passed 28/28, 2,002 assertions, with the pinned Bun runner.

Additional changed file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/📥️consumption/🔣️.json`.
