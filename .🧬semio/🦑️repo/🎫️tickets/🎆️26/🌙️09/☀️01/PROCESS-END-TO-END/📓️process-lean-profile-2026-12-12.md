# Process lean prototype profile

The canonical Cargo profile schema now opts the Hub Process component and the concrete, metal, robotic, and wood Process extensions into the existing prototype component-lean row. It renders actual Cargo selectors `lto="off"`, `opt-level="s"`, and `codegen-units=16`. Release already uses that row and its policy was not changed. The admission policy's cold lean component fallback is 3,072 MiB; learned matching-profile history can change an individual prediction, and strict admission and resource gates remain in force. No Process lean link has yet been measured by this change.

Cargo profile selectors participate in recipe and compiler identity. Lean and thin outputs must not be assumed cache-compatible; a fresh lean pass can require recompilation. An already-running thin process retains its captured policy.

Changed files:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/🪶️regular-wasi-lean/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/🪶️regular-wasi-lean/🟦️.ts`

The new test failed on the old thin policy, then passed against the edited schema. `repo tools exec --light bun -- test --timeout 60000` passed the full test file: six tests, 646 assertions. The independent @iarna/toml parser read the emitted selectors for every composition in prototype and release. A separate pre-edit `repo test-file` snapshot correctly failed the new regression.
