# Process3d Catalog Migration (2026-12-15)

## Design findings

- `Workshop::default()` is empty. Machines come from contributed catalogs (`🧩️extensions/{wood,metal,robotic,concrete}`, `process.machines` topic, `machinesJson`). Nothing replaced `generic_machines()`.
- The generic catalog was therefore re-derived from HEAD as schema-first JSON data in the new types: `🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🧰️generic-catalog/🔣️.json` (saw/cut, drill/drill, attacher/attach; en and de text, units, ranges, durations). The model lib exposes it as `GenericCatalog` (`MachineCatalog`, id `geometry`).
- The stale in-model Metal/Wood/Robotic/Concrete catalogs were removed.

## Migrated

- Model: Cargo dep `semio-framework-schema-registry` (workspace crate), lib root, snapshot re-exports (catalog API, `piece_id`, `attachment_id`, `piece_producer`, `routed_pass_bounds`, `validate_routed_step`), flow/scene converters (new `ProcessMeasure` variants, `input`, optional pose), diff (`label: Option<CatalogText>`), rename-machine mutation, its text DSL mirror and grammar, binary mounted decoder (rules as record list, `CatalogText` fields, `duration`, `description`, `Stock.material`), sqlite row iteration, host envelope byte accounting.
- JSON schemas: rename-machine `newLabel` and diff `Process3dMachinePatch.label` now `CatalogText`.
- Fixtures: about 40 mutation fixtures hand-migrated by `catalog-migration-fixtures.py` (kept as input script).
- Tests: model unit, binary, text snapshot and mutation tests rewritten for the new shapes (`GenericCatalog` replaces the old catalogs; new generic-catalog laws). An ignored `regenerate_example_fixtures` test rewrites the three example DSL assets from their authored scenes.
- Inferences lib: reduced to the inference plus descriptor, re-exporting `kernel-replay` and `capability-rules`; local old rule validation removed; `capability_for_measure_kind` now falls back to `GenericCatalog` and returns `Option`.
- `📦bounds` restored from `.cache/f/lost` (newest copy) to add `point_in_pose` and `point_at_pose` (fixes `capability-rules` E0432).
- Editor: catalogue panel and workpiece placement use `evaluate_capability`/`parameter_range_outcomes`/`blocks`/`outcome_reason` with locale-resolved `CatalogText`; harness seed catalogs, interaction-behavior and capability-recipes law test migrated.

## Verification

- `check -p semio-s-artifact-process-process3d-model`: passes (lib).
- `check -p p3d-slot-boundaries`: passes.
- `check -p process3d-capability-rules`, `-p ...-machine-planning`: no errors.
- `check -p ...-kernel-replay`: fails, not catalog related (see below). `inferences` is blocked by it.
- Model unit tests: not run; test targets depend on `inferences` and the editor crates, which depend on `kernel-replay`.

## Blockers (other agents' in-flight work)

1. Brep engine API: `kernel-replay/evaluation` still calls dropped engine methods `countersunk_bore_sync`, `annular_drill_sync`, `bent_sheet_prism_sync`, `convex_polygon_prism_sync`, `band_saw_piece_prism_sync`, `convex_prism_outline_admitted`. Copies are in `.cache/f/lost/*-g1-server/🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/*`; they use engine internals (`native.body`), so they need the `kernel_shapes` port (the earlier brep-api-port report covered only six methods). `lumps` was renamed to `lumps_sync`.
2. Capacity: `document-records` check is repeatedly refused for memory under concurrent load; retry when calm.
3. Not migrated, only partly checked: many editor and inferences test files still build `ProcessStep` without `input` and `Stock` without `material` (for example wasm, command-surface, timeline-drop, mesh-import, workpiece unit tests). Their replay semantics need the chained piece inputs from the redesign.
4. The three example DSL assets (`🖼️assets/🎬️demo`, `🌲️concrete-forest`, plate const in the text io file) are still old format; regenerate with `SEMIO_PROCESS3D_FIXTURE_DIR=<dir> ... -- --ignored regenerate_example_fixtures` once the tests compile.
5. Generated TS/GraphQL/proto leaves under `🧬️schema` do not yet contain `CatalogText` (generated, not hand-edited).

## Follow-up (same day)

- Stale constructors: `ProcessStep` without `input` (now `input: "stock"`, the default stock id) and `Stock` without `material` migrated in 16 files across editor, inferences, io, host, viewer and root tests. Replay-sensitive tests may still need real chained piece inputs; they will show once the test targets run.
- `kernel-replay` check: only the six brep-agent methods remain (confirmed after exporting `piece_id`, `attachment_id`, `piece_producer`, `routed_pass_bounds`, `validate_routed_step` from `snapshot`, and renaming `lumps` to `lumps_sync`). A background poll (`🗑️generated/catmig-poll.txt`) re-checks it every 20 minutes.
- Example DSL assets: still old format. The printed format of the new records (`CatalogText`, `duration`, rules list) cannot be verified without compiling the text tests, which depend on `kernel-replay`; hand conversion and the `regenerate_example_fixtures` consistency check are waiting on that.
- Model and editor test targets: not yet run, same dependency.

## Follow-up result

- `kernel-replay` now checks clean (rc 0) after the brep agent's port.
- Test targets (`test -p ...-model --test process3d_text_snapshot`) fail before reaching process3d code, in the framework crate `semio-plugin-testing-laws`: `settle_framework_reserved_admission_measured` is missing from `semio_plugin_instance_app`, and `store::snapshot_clone_preparation` lacks `take_seal_traversal_costs`, `take_seal_windows` and `SealTraversalCost` (`🧪️artifact-app-laws/🦀️.rs:157`, `...fixture-dispatch-steps-and-document-loading:153`). This is other agents' in-flight framework work and blocks every model and editor test target.
- The example DSL assets stay in the old format: the printed form of the new records cannot be confirmed without running `regenerate_example_fixtures` (already in place and env-gated), so hand-writing them blind was not done.

## Follow-up 3 (mutation sweep, check --tests, tests)

- create-machine label now formats `label.en` / `label.de` explicitly; no Display on CatalogText. Other `mutations/*` crates swept: clean.
- `inferences` is a thin crate again: re-exports kernel-replay and capability-rules, mounts `tree_evaluation` (adds `replay_process`, `mesh_from_handle`), and carries the routed-pass, wet-cure, tool-volume and duration helpers restored from `.cache/f/lost`.
- Editor: inspection (Frustum, locale-resolved parameter labels, `workpiece_target` slice), catalogue/workshop (`Arc` iteration), `preview` panel mounted, 11 labels added to `Process3dLabels`. Host envelope handles `Frustum`. Timber replay fixture re-authored with chained `input` and current machine ids.
- `check --tests` (`catmig-check-tests9.txt`): remaining errors are outside the catalog area: config crate (`Process3dConfigAddContributions`, `SetIsolated`, `isolated_piece`), host `Process3dMembers` export, workpiece window labels (`profile_*`, `plunge_*`, `route_*`) and store-preparation refusal helpers.
- `regenerate_example_fixtures` and model tests: blocked by framework `semio-plugin-testing-instance-laws` (`TypedOperationResultLane::HostCancel` missing in `semio_plugin_decl_app::tool_contract`, while `🎭️actor/🖼️wire-turn/📬️typed-operation` defines it). The three example DSL assets are still in the old format.
