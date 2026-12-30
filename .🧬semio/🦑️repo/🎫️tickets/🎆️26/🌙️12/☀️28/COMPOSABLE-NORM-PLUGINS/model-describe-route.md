# Focused managed model Describe route

The native planner selects a separate graph target only for a finite release model selection with exactly one managed snapshot source. The existing managed release birth authority and held-plan/outcome checks determine this scope. Other Describe modes and other subcommands keep the original target. The new script entry validates the same managed request and forwards its arguments unchanged. Its dependencies retain the Describe emitter, Flow generator and both StdIO generators; browser support and native transpilation are not model stages. The original workspace components target remains unchanged.

The existing Describe parser does not accept --check-source or --locked; those requests continue through the existing target. Prototype and non-managed Describe requests also retain the existing target. The root target itself declares no per-target configurations; the native planner forwards the explicit release configuration.

The focused test initially failed with the target missing (`20261229T195724816Z-71689-ds9ujz`). After implementation, shared routing cases, SQLite dependency comparison, refusal and unchanged forwarding passed 3 tests and 21 assertions (`20261229T200000742Z-78101-m4ohfr`). Admission and held-source birth tests passed 30 tests and 204 assertions (`20261229T195845432Z-74606-u87qiq`). Tree-sitter parsed both modified Rust files without errors (`20261229T195911308Z-75913-n2uz76`).

At 20:52 UTC the managed single-package Rust run `20261229T201422782Z-14375-jttnxb` passed all 11 release-command library tests, including `managed_model_routing_matches_shared_cases`, under locked offline Cargo. Native CLI rebuild, sealed promotion and a managed graph plan of the narrower entry remain pending. The active broader run uses the original entry and its verified graph plan.

Files changed:

- 📋️project.json
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🦀️.rs
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🧪️tests/🦀️.rs
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🧪️tests/model-route.json
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🧪️tests/model-route.test.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json
