# Browser actor managed toolchain

The authored workspace Bun lock selects JCO 1.39.0, jco-transpile 0.20.0, Preview2 shim 0.30.0 and TypeScript 5.9.3. The actor previously required three older versions, which are absent from this lock and would reject the installed managed toolchain before code generation.

The browser-bundle schema now owns a closed current toolchain catalog. The actor uses its versions for lock rows, installed manifests, generated manifest and compiler policy. The signed actor policy identity, directory schemas and dependent fixtures use the corresponding JCO identity. The managed package lock and dependency installation remain unchanged.

The neutral current-toolchain fixture compares schema policy and actual Bun lock with SQLite JSON as an independent oracle, checks installed resolved manifests, and compares the real manifest parser against AJV for the schema-owned cases. Focused run: three tests, 38 assertions. The prior pinned-policy contract fixture and its existing contract test were updated. The installed transpile entry still has the two expected named core modules and fetchCompile loader.

A separate installed JCO API smoke is recorded in retained-cut-catalog-execution-sequence.md: it establishes the generate call shape on an empty component, not the complete asynchronous ABI or the signed Hub acceptance. No compiler build or dependency installation was run for this correction.

## Live supervised verification

The active signed Hub had loaded the old actor module before changing its schema. It observed the real Rust-side policy change on `ec61817c66db` after 749 Cargo artifact events, reached its final managed source retry, and captured `b67fe52f4cf9`. The original module statically imports its policy and also embeds the actor identity. Reusing the already-loaded process after source recapture would leave that code stale. The exact owned supervisor, capacity parent and Hub child settled after graceful cancellation. The signed route was relaunched through normal capacity admission at 10:44 UTC to load and exercise the repaired policy. The independently owned standalone GIS2D build stayed live. No signed publication or map image is verified in this record.
