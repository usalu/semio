# Zero-direct contributor census

The 5,691-row SDK census has zero direct rows for the following 25 registry owners. The generated registry maps each to an extending host and a contribution consumed by that host; zero direct rows alone is not evidence that MCP discovery is missing a capability.

- `cad` consumes `cad.computer`: `cad-extension-aec-building`, `cad-extension-aec-building-energy`, `cad-extension-aec-building-structure`, `cad-extension-spatial-shape`.
- `flow` consumes `flow.extension`: `flow-extension-bim`, `flow-extension-brep`, `flow-extension-dictionary`, `flow-extension-draw`, `flow-extension-list`, `flow-extension-logic`, `flow-extension-math`, `flow-extension-primitive`, `flow-extension-text`.
- `imperative` consumes `imperative.module`: `imperative-extension-control`, `imperative-extension-effect`, `imperative-extension-logic`, `imperative-extension-math`, `imperative-extension-text`.
- `process` consumes `process.machines`: `process-extension-concrete`, `process-extension-metal`, `process-extension-robotic`, `process-extension-wood`.
- `sourcing` consumes `sourcing.module`: `sourcing-module-beams`, `sourcing-module-slabs`, `sourcing-module-windows`.

`mcpComponentModelClosureV1` in `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/📦️component-models/🧩️closure/🟦️.ts` includes each matching contributor for its host and transitive dependents. The stdio entrypoint reads this registry and supplies the closure. For flow, procedural generation2d `🎮️commands/🧩️set-contributions/🦀️.rs` explicitly installs paged `flow.extension` contributions into the operator registry.

Limits: this is registry and source inspection, not proof that each model is built, staged, admitted, or executable, nor proof of the consumer routes for the other four families. The census does not test contributor behavior. No specific missing discovery or model closure is established; next verify each host consumer route and perform representative real host operations with its staged contributors before claiming end-to-end coverage.
