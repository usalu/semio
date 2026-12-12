# Inventory: procedural / generation3d (2026-12-10)

This is a read-only audit. Paths below are relative to the repo root.
- `P` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/`
- `P2` = `P/🏅️standards/🔖️1/🪆️subsets/✳️any/`

## TypeScript tests (72 files)

| Area | Location | Files |
|---|---|---|
| Editor | `P2/✏️editor/**/🧪️tests` | 19 |
| Examples | `P2/📚️examples/<example>/🧪️tests/🧩️example/🟦️.ts`, plus `P2/📚️examples/🧪️tests/🧩️geometry` | 10 |
| IO | `P2/🚪️io/**` | 7 |
| Geometry inferences | `P2/🧬️schema/💡️inferences/📐️geometry/**` | 26 |
| Schema mutations and transforms | | 2 |
| Preview-eval | `P2/🧵️preview-eval/**` | 5 |
| Status contract and gesture rearm | `P2/🧪️tests` | 2 |
| Host geometry-service unit | | 1 |

The nine examples:
- hexagonal-mushroom-column
- sphere-cut-with-torus
- box-shell-preview
- box-fillet-preview
- rectangle-extrude-volume
- mesh-workbench
- sphere-box-fuse
- face-sweep-extrude
- rectangle-wire-preview

Adjacent tests outside this artifact:
- `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/🧪️tests/*`
- `✏️s/🧪️tests/🏘️plugin-composition/🌀️procedural-formats*`
- `✏️s/🧪️tests/🏘️plugin-composition/🚀️procedural-renderer-boot`

## Rust crates

- The g3d tree has 94 `Cargo.toml` files.
  - The root package is `semio-s-artifact-procedural-generation3d`.
  - The others are named `semio-s-artifact-procedural-3d-*`: editor, viewer, io, geometry, mesh, brep, mutations, preview-eval, host and others.
  - The test-support crates (testkit, geometry oracle, mesh harness, construction, phased-job) sit under `P/🧪️tests/*`.
- Hub crates:
  - `semio-hub-procedural`
  - `semio-hub-procedural-component` (the wasm guest)
  - `semio-hub-procedural-generation3d-{editor,viewer}-app`
- Composition crate: `semio-s-composition-laws` (`✏️s/🧑‍💻dev/🧩️composition`).

## Language-agnostic tests

- Python:
  - `P2/🧪️tests/📐️example-geometry-3d-1/🐍️.py`
  - `P2/🧪️tests/🚪️io-procedural-3d-1/🐍️.py`
  - `P2/🧪️tests/🧊️mutate-procedural-3d-1/🐍️.py`
- JSON: 378 fixture files under `🧪️` or `🧫️` paths, mostly per-mutation snapshot fixtures.

## Journeys

- Suite: `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json`.
- It has three journeys: mount, examples and inspection.
- Each journey file is a thin wrapper around `osDevJourneyTestsV1`.

## Launch

- `.claude/launch.json` entries:
  - `generation3d-react`: `repo ./📜️script.ts dev playground generation3d react prototype`, port 6018.
  - `generation3d-wgpu`: port 6118.
- The `journeys-generation3d` target is in `✏️s/🧑‍💻dev/📋️project.json`.
- The playground command is in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/`.
