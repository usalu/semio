# Extension schema core: report (2026-12-06)

## Done
- Schema (`ANY/🧬️schema/📸️snapshot/🪚️machines-and-catalogs`): CatalogText, ParameterUnit, PlacementQuantity, Comparison, RuleSeverity, RuleOperand, CapabilityRule (left/right are `#[dsl(block)]`), CapabilityParameter, CapabilityDuration, MeasureRecipe slotCut/sphereCut/sphereAttach, localized Capability/WorkshopMachine, `MachineCatalogs = Generic | Contributed`, `generic_machines()` (en/de, units, ranges, durations). Metal/Wood/Robotic/Concrete catalogs deleted.
- Inference API (`ANY/🧬️schema/💡️inferences`): PlacementContext, ValidationContext, RuleOutcome, evaluate_capability, parameter_range_outcomes, blocks, outcome_reason, edge_distance, tool_volume, estimate_duration_seconds, extended measure_for_capability.
- Facets mirrored: TS, JSON schema, proto/graphql, sqlite (3 new tables, semantic cell counter now uses real enum names and 24/16 byte operand rows), binary snapshot decoder (Block-wrapped fields re-wrapped, Block shape unwrapped on begin), text io, mutations, clipboard, diff. Editor `parameter_constrained` uses clamp+step semantics.
- Fixtures by hand/script: demo, concrete-forest and plate DSL assets regenerated (generic machines + converted extras), sqlite fixtures (Rust `full()` aligned to the independent TS factory), mutation fixtures, host-configuration fixture, `🧪️tests/🔬️unit/🧫️fixtures` variants (9 recipes).
- Contribution plumbing: `payload_fields` of the host projection no longer demands a string `label` (label is now `{en,de}`); harness demonstrator pack reduced to 4 catalogs x 3 machines x 1 capability so the distilled roster stays inside the 24 KiB lane.
- Tests: case table `🧮️rule-cases/🔣️.json` consumed by `process3d_inferences_rules` plus an independent serde_json recomputation.

## Test results (prototype, cargo)
- inferences: 5 + 16 (`process3d_inferences_rules`) + 10 pass.
- model: unit/text/sqlite targets pass (sqlite 13/13, retained-mounted-laws pass after the Block fix), top-level `process3d` lib 15/15.
- mutations 114/114, io, commands, kit, host, examples, modes, config, presence, model-diff: all pass (41 targets, 311 tests, 2 failures at that run; one fixed afterwards, the other below).
- editor: interaction_behavior 34/34, panels_catalogue 13/13, original_host_configuration 1/1, panels_workshop 14/17, production_and_clipboard 11/12.

## Failing, not resolved
1. panels_workshop (3): `shipped_extension_descriptors_deliver_installable_machines` (0 of 4), `every_shipped_extension_capability_changes_the_workpiece_volume_as_declared` (now enforces stock-limit rules), `shipped_extensions_replay_mixed_capabilities_on_one_workpiece`. They read the real extension crates under `🧩️extensions/*`, which belong to the extension agent (still old-shape machine JSON).
2. production_and_clipboard `vcs_artifact_app_production_maintenance_swap_publishes_the_deep_document`: decode stays Pending with receiving-scope denials. Fails identically with the rules removed from the mutation fixture, so not caused by the rule operands; I could not attribute it (framework retained-grant behavior).
3. panels `preview::tests::a_capability_within_every_limit_is_ok_and_a_failed_error_blocks` (editor-UI agent's file): fixture depth 0.0035 is below the declared min 0.01, so `parameter_range_outcomes` correctly blocks; the test data needs `depth >= 0.01`.

## Not done / caveats
- TS/bun lane edited but never executed locally (bun is not installed in my shell; the sqlite public test did run it through the repo toolchain and passes).
- Shared rust image filled repeatedly; I deleted stale `.relayout-*` lane leftovers and incremental sets. No ticket generated folder removed.
- Temp regenerator and diagnostics removed; ticket scripts kept: `schema-core-*.py`.
