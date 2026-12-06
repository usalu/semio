# 🗺️ Procedural 3D Runtime Map

## Launch
- React: `repo ./📜️script.ts dev playground generation3d react prototype` (port 6018); WGPU: same with `wgpu` (port 6118).
- URL: `http://127.0.0.1:6018/?plugin=generation3d&example=🥽️mesh-workbench` (`&role=viewer`). Boot query contract: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔗️boot-query/🟦️.ts`.
- `.claude/launch.json` entries `generation3d-react-native` / `generation3d-wgpu-native` call obsolete ticket scripts.

## Journeys / tests
- Journeys: `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/` (mount, examples, inspection).
- Composition tests: `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d`, `…/🧩️generation3d-example-geometry`, `…/🔁️generation3d-incremental-eval`.
- TS: `@semio-tech/procedural-generation3d:test`; Rust: `@semio-tech/procedural-generation3d-rs:test` + `verify-*`.
- Plugin TS script lists `📚️examples/🍄️hexagonal-mushroom/…`, which does not exist (should be `hexagonal-mushroom-column`).

## Examples (9)
`🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/`: hexagonal-mushroom-column, sphere-cut-with-torus, box-shell-preview, box-fillet-preview, rectangle-extrude-volume, mesh-workbench, sphere-box-fuse, face-sweep-extrude, rectangle-wire-preview.

## Prior open issues
- 09/09 PROCEDURAL-3D-END-TO-END: React mounted run stalled in `samplingEdges`; `flow.extension-not-contributed`; export/reimport never ran.
- 08/29: ~148 `#[cfg(test)]` errors in crate tests.
- Root `Cargo.toml` still lists old procedural paths (lines ~745-747, 804).

## MCP gateway probe (semio MCP, 2026-12-05)
- `artifact.create` kind `s.procedural.generation3d` → SUCCEEDED (1140 bytes).
- `artifact.validate` on the fresh artifact → invalid, diagnostic `epoch deadline exceeded`.
- `artifact.export` default format → `BUDGET_EXCEEDED: guest poll reached its wall budget before it settled (fuel spent ≈7.1e9)`.
→ The guest wasm spends >7e9 fuel on an empty document: a hot loop or a pathological cold path in validate/export.
