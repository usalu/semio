# Cargo unit boundary refusal

Read-only diagnosis of release `20261220T062809269Z-48747-bojoqg`, retained source `eb688d97d43a`. Its complete terminal reports exit 1 during `cargo:unit-graph`: `Closed Cargo compilation graph refused: /units/399/boundary must match one anyOf branch`.

`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/🟦️.ts:25-26` forwards `owner.metadata.semio["rust-source-boundary"]` unchanged, sorts units by ID and validates the whole graph. Its closed schema `🕸️units/🧬️schema/🔣️.json:173-201` permits null, or an object requiring all three positive integer keys `maxSourceBytes`, `maxSourceFiles`, and `maxActiveLines` with no other properties.

The retained new CLI dependency `semio-framework-repo-serve-command`, manifest `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/📦️packages/🦀️rust/Cargo.toml`, declares only `maxActiveLines = 3600`. It therefore fails this graph schema if present as a unit. A bounded TOML scan of the retained Repo product manifests found it was the only partial boundary object in that scope. The log does not retain the sorted graph for direct identification of index 399, so its exact index is inferred rather than independently proven.

The existing Limits crate boundary contract explicitly treats absent fields as repository defaults (`📚️library/🏗️build/🚧️limits/🦀️crates/🦀️.rs:35,84-88`). Resolve the inconsistency at the common boundary contract or canonical projection, preserving the authored 3,600 cap and physical upper bounds. Test a real partial metadata object, complete object, null, unknown key, zero and oversized value against both graph and source admission. No compiler or new Cargo run was started.

## Cargo graph correction

The managed install on cut `eb688d97d43a` ended with exit 1 during Cargo graph construction at `/units/399/boundary`. The new serve package sets only its active line limit at 3,600. Repository defaults cover the other axes during admission. The graph schema previously required every crate override to specify all three axes and dropped the graph before the source check. This was the only incomplete override among the frozen Repo product manifests. Direct identification of unit 399 remains pending because the retained output contains only the validator path.

The compiler graph now accepts any subset of the three named positive-integer overrides. The existing per-unit policy still supplies omitted limits and caps explicit overrides. The schema still rejects unknown keys and invalid values. The shared fixture reproduced three rejected valid cases before the correction. Afterward, the production graph projector and independent Ajv validation agreed on all eleven vectors. Thirteen focused graph tests passed with 36 assertions overall, and scoped whitespace validation passed. A single replacement request was submitted after confirming all earlier installs were terminal.
