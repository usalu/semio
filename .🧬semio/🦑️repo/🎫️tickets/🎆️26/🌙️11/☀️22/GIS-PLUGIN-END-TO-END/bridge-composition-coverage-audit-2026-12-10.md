# GIS Bridge and Hub Composition Coverage Audit

## Mutation bridge

`✏️s/🔌️plugins/🌍️gis/🏭️bridge/🦀️.rs` reads production `Mutation::DESCRIPTORS` for five aggregates: map document, map editor window config, map viewer window config, terrain document, and terrain editor window config. Its `list-mutations <artifact> <standard> <subset> [<surface>]` command accepts exactly those five coordinates, filters leaves to their owner subtree, excludes editor/viewer state lanes from document inventories, and emits the v2 runtime-inventory JSON. Unknown coordinates or commands exit 2. The bridge script is invoked by repository test inventory orchestration; this audit did not execute a bridge binary or establish inventory parity.

## Composition and registration

`🌎️hub/🧩️compositions/🌍️gis/🦀️.rs` registers map and terrain artifact definitions, native editor and viewer registrations, each surface's mutation roster, both artifact activations, and the map SVG host media handler. The Rust `surface` tests assemble the actual plugin, verify exact artifact identities and four role IDs from `🧪️tests/🧫️fixtures/🪪️artifact-identity/🔣️.json`, and check shared dialect and viewer laws. The map viewer's test verifies migrated action classification rather than directly running the generic viewer non-mutation law; its comment identifies the artifact-level retained-window tests as complementary coverage.

## Verification routes and limits

- `repo run @semio-tech/gis-plugin:test` runs the codec receipt oracle and Rust package tests including the composition surface tests; this is a native build, not a lightweight static check.
- `repo run @semio-tech/gis-plugin:component-cold-map-patch-check` checks fixture admission, hostile fixture alterations, source markers, and manifest wiring; it explicitly does not claim component build or browser acceptance.
- `repo run @semio-tech/gis-plugin:component-cold-map-patch-native-check` produces a fresh GIS component and runs two exact Wasmtime laws for cold map load/patch and stale authority rejection. Its own output explicitly excludes Hub selection and Shell browser acceptance.
- `repo run @semio-tech/gis-plugin:durable-three-store-assembly-check` and `:durable-three-store-assembly-native-check` provide source and native routes for the distinct three-store assembly contract. `:hub-edit-durability-check` drives a running process and depends on the OS MCP build.

The fast MCP `component-cold-map-patch-check` invocation did not return after more than 30 seconds and was cancelled under the host resource constraint. Directly invoking `repo ./📜️script.ts component-cold-map-patch-check` in the package directory failed with `Original parent Script process invocation required`; the declared project target is the supported entry point. No runtime test passed in this audit, and no concrete production defect was established by static inspection. In particular, passing a source check alone cannot establish live Hub selection, Shell interaction, or end-to-end durability.
