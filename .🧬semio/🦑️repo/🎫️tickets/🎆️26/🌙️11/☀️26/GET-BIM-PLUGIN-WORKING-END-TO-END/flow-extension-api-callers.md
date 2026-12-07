# Flow Extension API Callers (2026-12-05)

No cargo build ran. Verified by reading the runtime source and `repo limits` (only the pre-existing lock-edge OVER rows).

## Current signatures (runtime `🧰️framework/.../🔌️plugin/🧩️extension/🛬️lifted/🏃️runtime/🦀️.rs`)

- `extension_dispose_cold(cx: &mut StepContext) -> Result<(), OriginalTurnFailure>`
- `async extension_invoke(capability, request: &[u8], cx) -> Result<ExtensionInvokeStep, Fault>`; one call is one turn, first turns carry `payload: None`, so callers loop turns until `payload` is `Some`.
- `evaluate_invoke_json(owner: &mut ExtensionEvaluationResources, request: &[u8], cx) -> Result<ExtensionInvokeStep, Fault>`; the cursor keys on the request slice pointer and length, so one round reuses the same buffer.
- `.payload` is a Pack value record body, NOT JSON: decode with `pack::record::decode_value_record_body_exact(bytes, 1, &pack::record::DecodeOptions::default().limits)` then `semio_framework_pack_json::from_dsl_value`. The first BIM update parsed it as JSON and asserted a single turn; both were wrong and are corrected.

## Changed files (under `✏️s/🔌️plugins/`)

- `🌊️flow/🧩️extensions/🏗️bim/🧪️tests/🔬️unit/🦀️.rs`: loops `host_turn` + `resolve_ready(extension_invoke(..))`, decodes Pack, disposes in a host turn, `retire_host()`.
- `🌊️flow/🧩️extensions/🏗️bim/📦️packages/🦀️rust/Cargo.toml` and `🏗️bim/Cargo.lock`: dev-dependency `semio-framework-async` (for `resolve_ready`), hand-added to the lock entry.
- `🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️unit/🦀️.rs`: `extension_bundle_extends_flow_and_evaluates_box` same pattern; new helpers `evaluation_caller`, `evaluate_round`, `evaluation_envelope`, `admit_evaluation_owner`, `close_evaluation_owner`.
- `📐️brep/📦️packages/🦀️rust/Cargo.toml`: dev-dependency `semio-plugin` with `artifact-app-testing` (for `OriginalFixtureCaller`; same package, no lock change).
- `📐️brep/🧪️tests/🔬️extension-guest-standalone/🦀️.rs`: both `extension_dispose_cold()` sites now dispose in a host turn and retire the caller.
- `📐️brep/🧪️tests/🔬️evaluate-budget/🦀️.rs`: `BudgetRegistry` admits its registry on construction, derefs the now-`Option` `registry()`, closes through `close_evaluation_owner`; the five `evaluate_invoke_json(&registry, bytes)` calls use `evaluate_round(&mut registry.0, &request)`.
- `📐️brep/🥽️mesh/🧪️tests/🔬️unit/🦀️.rs`: `TestGeometryRegistry` admits on `new`, `owner()` accessor, Deref expects, Drop closes via helper; the five `evaluate_invoke_json` calls use `evaluate_round(registry.owner(), ..)`; `drain_cancelled_mesh_evaluation` takes `&mut`; three tests bind `let mut registry`.
- `🌊️flow/🧩️extensions/🖍️draw/🧪️tests/🔬️unit/🦀️.rs` and `📖️playbook/🧩️extensions/🌀️procedural/🧪️tests/🔬️unit/🦀️.rs`: dispose with an admitted `OriginalFixtureCaller` context, then `retire(fuel)`. Both crates already had the testing feature.

Already current, untouched: `🧑‍💻dev/🧩️composition/…/🔬️brep-extension`, `📐️brep/🥽️mesh-workbench.rs`, `🧵️original-close.rs`, `💡️inferences/📐️geometry/🦀️.rs`, and all framework callers (flow wasm, plugin reactor, renderer, mcp).

## Residual drift in the brep test tree (outside the three names, not changed)

- `extension-guest-standalone`: `bundle.invoke(cap, bytes)` (12 sites) and `bundle.artifact_infer(bytes)` (3) lack `cx`; `semio_plugin::wire_artifact_infer(bytes).await` (3) is now `wire_artifact_infer(gateway, bytes, cx)`.
- `🥽️mesh` unit: `retire_cancelled_evaluations_close_step(&registry, body, items)` and `evaluation_retirement_pending`-style calls now take `(owner, body, &mut RetainedAllocationEffect)`.

## Compile recipe (run when the native build is finished)

1. `repo cargo --store=shared --configuration=prototype -- generate-lockfile --manifest-path <workspace Cargo.toml>` for the flow extension workspaces (BIM lock was hand-edited).
2. `repo cargo --store=shared --configuration=prototype -- test -p semio-s-plugin-flow-bim --lib`
3. `... test -p semio-s-plugin-flow-draw --lib`, `... -p semio-s-plugin-flow-procedural --lib` (check exact package names with `repo show_projects`).
4. `... test -p semio-s-plugin-flow-brep --lib`: expect the residual errors above first.

## Residual drift fixed (brep test tree, no cargo build; rustfmt syntax check only)

- `🧪️tests/🔬️unit/🦀️.rs`: `EVALUATION_TURN_GRANT` now `pub(crate)`; new helpers `retire_cancelled_turn(owner, items, copy)` and `retire_cancelled_funded(owner, bytes)` drive `retire_cancelled_evaluations_close_step(owner, body, effect)` through `close_original_effect_step` on one original caller turn and return the `RetainedCloneProgress`.
- `🥽️mesh/🧪️tests/🔬️unit/🦀️.rs`: the three old `(registry, items, bytes)` calls use those helpers (the two Blocked assertions became "no progress" assertions; the Pending/Complete matches became `copied_items <= 1`).
- `🔬️extension-guest-standalone/🦀️.rs`: new helpers `bundle_invoke` (turn loop until payload, returns `Result<Vec<u8>, Fault>`), `bundle_infer` (turn loop over `ExtensionBundle::artifact_infer(bytes, cx)`), `bundle_close_step` (`retirement_turn`, grant stays explicit). All 13 `invoke`, all `artifact_infer`, and all `close_step(grant)` sites use them; invoke payloads decode with `evaluation_envelope` (Pack record body, no longer JSON), `cancellation_acknowledgement` uses it too; `geometry_test_envelope` / `geometry_test_mesh_pack` take `&mut`.
- The 3 `semio_plugin::wire_artifact_infer(bytes)` sites: `ArtifactInferenceGateway` is not nameable from `semio_plugin` (only the function is re-exported) and the runtime wire path needs a thread-local installed bundle, so they now call `bundle_infer(&bundle, ..)` on the local bundle (same resource-owner inference context, same one-round result) instead of install/activate/`extension_dispose_cold`, and the bundle is closed with `close_geometry_test_bundle`. Using the real gateway signature would need a new `semio-plugin-extension` dev-dependency and a hand-edited lock; not done.
- Repo-wide grep of `✏️s` and `🧰️framework` for old shapes of `ExtensionBundle::invoke/artifact_infer/close_step`, `wire_artifact_infer`, `retire_cancelled_evaluations_close_step`, `evaluate_invoke_json`, `extension_dispose_cold`, `extension_invoke`: no other stale callers (math `⏱️retained.rs`, BIM, draw, procedural, generation3d, framework already current).

Unverified until compile: `RetainedCloneProgress` field names used in the mesh assertion (`copied_items`), `InteractiveJobCloseStep::progress()` return type, and whether `OriginalTurnFailure`/`ExtensionInvokeStep.refusal` implement `Debug` for the `{:?}` assertion in `bundle_invoke`.
