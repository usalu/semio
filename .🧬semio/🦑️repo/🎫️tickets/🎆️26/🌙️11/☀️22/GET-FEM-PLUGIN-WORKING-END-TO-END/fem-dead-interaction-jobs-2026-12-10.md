# Removal of the dead interaction job factories (2026-12-10/11)

Lane `C:\t\dj`, `-j 3`, native only.

## Removed (framework `🔌️plugin`)
- `👷️job/🏛️reserved/🦀️.rs`: the six `framework_reserved_job!` declarations (clearSelection, interactionHover, interactionSelect, selectAll, setInteractionGranularity, setSelectionMode) with their jobs and factories, their arms in `framework_reserved_route_job`, their six `registry.register` calls, their six `FRAMEWORK_SHARED_ACTION_DESCRIPTOR_ROUTES` rows (12 -> 6) and the unused imports.
  `join_framework_shared_action_dispositions` now also marks `INTERACTION_ACTION_IDS` migrated, so the verbs stay UI-dispatchable without a factory.
- `🧵️instance/🧷️command-routes/.../🧊️reserved-routes/🦀️.rs`: the interaction check moved before the proof lookup (no factory contract is needed); fixed limits come from new `INLINE_INTERACTION_MAX_DECODED_ITEMS` / `INLINE_INTERACTION_MAX_OUTPUT_BYTES` in `🕹️interaction/🧭️topology/🦀️.rs`.
- Schema/fixtures: `🧵️job/🧪️tests/🧫️fixtures/⚖️shared-framework-action-routes-law.json` (6 routes + `inlineInteractionVerbs`), `🎮️command/🎟️typed/🎟️proof/🔣️.json` (targetOrdinal 2), `🏛️declarations/🧪️tests/🔣️.json`, TS laws `tool-job-coverage/{📋️inventory,⚙️fixed-operation}` (reserved ids, counts, exact join text, inline ids).
- Tests: part-6 factory-key law (12 -> 6 rows, registered-without-declaration set), part-6 imports, part-7 shared-job and currency laws now use `FrameworkSetHistoryCommandFilterJob`; stale doc comments (part-5, generation3d/2d fixtures, retained-command capacity).

## Fixes needed after the crash
- Both FEM proof catalogs declared `bounded_first_step` for every tool while the factories declare `bounded_one_shot` for the one-shot tools (`typed_join=false`). `bounded_first_step_tool_proofs!` now uses the per-tool form with `fem3d_tool_contract` / `fem2d_tool_contract`.
- `bounded_one_shot_reduce` override had gone missing in both play-apps (37 failures "without its reducer"); restored, exactly one per editor.
- Corrupt third-party artifacts in the lane wiped.

## Results
- Hub `cargo check -p semio-hub-fem-component`: ok.
- 3D `editor_app`: full run 129/130; the single failure (setCamera 27 turns vs 20) passed on the current tree after the peer restored the `Copy` model-window config: `command_cost::` + `gumball` 21/21.
- 2D `editor_app`: 150/151, only `model_window::the_model_body_draws_the_gumball_its_window_config_describes` (the other agent's known test; run predates the config restore).
- Grep for the removed jobs/schemas: clean.

READY FOR WASM
