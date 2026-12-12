# Process Extension Catalogs (2026-12-06)

Machines / capabilities / rules (warnings) per extension, from the serialized catalogs:

| Extension | Machines | Capabilities | Rules | Warnings |
|---|---|---|---|---|
| metal | 14 | 22 | 103 | 42 |
| wood | 13 | 19 | 91 | 38 |
| concrete | 12 | 15 | 66 | 32 |
| robotic | 10 | 22 | 145 | 53 |

All machines, capabilities, parameters and rule messages carry en/de CatalogText. All parameters have SI unit, min, max and step; durations are per capability. The new recipes slotCut, sphereCut and sphereAttach are used. Each catalog has parameter-to-parameter rules (slenderness 10d warning / 20d error, depth ratios), placement rules (edge distance, including anchors at 1.5 x embedment), stock-vs-parameter rules and constants (clamping minimum, burn-through, reach envelope). Metal stud welder uses MinDimension >= d/4. Concrete anchors use a margin rule (height >= embedment + 30 mm) and a warning at 2 x embedment.

## Tests

`repo capacity run --memory=5500..7000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-plugin-process-<x>` (the `repo ./script.ts test` form fails with "Original parent Script process invocation required").
- metal 10/10, wood 10/10, concrete 10/10, robotic 10/10 (40 total, 0 failed). Each: id uniqueness, recipe and rule parameter resolution, range/step grid/units, en/de texts, exhaustiveness, rule coverage (warning, placement, parameter-parameter, blocking rule per capability), durations, JSON round trip with the serde_json oracle, identity, bundle topic payload (label is {en,de}).
- Oracle (`🧪️tests/🔬️catalog-json/🦀️.rs`) now also cross-checks with serde_json that recipe fields and rule parameter operands resolve, defaults are in range on the step grid, factors are positive, texts non-empty, durations positive. Fixture `🧪️tests/🧫️fixtures/🔣️.json` updated.
- The bundle test uses `semio_plugin_testing_caller::OriginalFixtureCaller` (dev-dependency added to the four Cargo.toml); the old `semio_plugin::app::OriginalFixtureCaller` no longer exists.

## Scripts (this folder)
`gen-extension-helpers.rs.txt`, `catalog-bodies/*.rs.txt`, `assemble-extension-catalogs.py` (writes the four `🦀️.rs`), `gen-extension-tests.py`, `gen-extension-fixture.py`, `update-extension-descriptors.py`.

## Not done
- `🧩️component/🛂️.descriptor.semio` (binary) is NOT regenerated: `repo run @semio-tech/process-extension-<x>-rust:package` failed in an unrelated dependency (`framework-editor-rs:wasm`: "wasm-bindgen 0.2.129 is required; run repo run workspace:deps-wasm"). `🧩️component/🔣️.json` was updated by a one-off script from the real serialized catalogs (label `{en,de}` + `machinesJson`); rerun `package` to refresh the binary.
- `Cargo.lock` of the extension workspaces not re-resolved manually after the new dev-dependency (repo cargo accepted it).
- Memory floor on the machine forced `--memory=5500` for some runs; builds queued behind other agents and once hit ENOSPC on the shared compiler image (retried).
