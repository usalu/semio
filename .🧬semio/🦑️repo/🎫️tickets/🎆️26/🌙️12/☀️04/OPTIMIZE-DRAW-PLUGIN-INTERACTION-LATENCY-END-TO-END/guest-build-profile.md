# Guest Build Profile for Interactive Draw Latency (2026-12-04)

## How constraints apply
- `🌎️hub/Cargo.toml` (the workspace that builds `semio-hub-draw-component`) and the draw artifact/extension manifests map to group `runtime` in `📋️constraints/🔣️.json` (`owners`). `🧰️framework/Cargo.toml` maps to `framework`, `Cargo.toml` to `repository`.
- `planCargoProfilePolicyV1` turns the owner's rows into `packageOverrides`; `renderCargoProfileConfigurationV1` emits `profile.<mode>.package."<name>".opt-level=N` selectors. Before: only prototype applied rows, release applied none, so release wasm was opt-level `s` everywhere.

## Decision
- 124 hot crates get wasm opt-level 3 in groups `runtime`, `framework`, `repository`: all non-test `semio-framework-2d*` (booleans, path-flatten, path-stroke, regions, engine, compute, retire, trace, text/font shaping, unicode), `semio-framework-job-*` (clock, context, context-step, native-turn/decode/encoding, outcome, payload, receiving, recorded-clock, return*, work-grant, worker, ...), `semio-framework-value-*` (retained-work, retained-map, retained-clone, native-* engines, paged, ordered, sort, schema, ...), `semio-framework-actor-retained-*`, `semio-plugin-retained-work/command/command-operation`, and `semio-s-artifact-draw-drawing-scene{,-mounted,-paint,-support}`. List derived from the transitive dependency closure of the draw component, excluding test, derive (proc-macro), conformance, headless and preview crates.
- Rows now apply to wasm in release as well (wasm rows only; native release is already opt-level 3 by `release-native`). Planner change in `🟦️.ts`.
- Base `prototype-component` / `component-lean` / `release-wasm` stay at `s`: the cold bulk (glue, bindings, hosts, WIT) keeps the size and compile-memory profile and the artifact ceilings (`component-lean` is also the release browser-lean setting); the hot loops are covered by per-crate rows. Raising the base to 2 would raise compile memory and wasm size for every plugin without helping hot paths beyond these rows.
- Opt-level 3 everywhere (not 2): `repo limits` reports no recorded compile-unit memory peak for these crates (no unit is guessed), so no memory evidence forces 2. Fall back to 2 per crate if a warden later records a peak near 1536 MB.
- Selector budget: prototype wasm in `runtime` = 69 native + 162 wasm + base keys, below `maximumSelectors` 256.

## Changed files (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/`)
- `📋️constraints/🔣️.json`: 124 wasm rows added per group; wasm rows sorted.
- `🟦️.ts`: overrides applied to wasm in release.
- `🧪️tests/🟦️.ts`: policy oracle accepts release wasm rows; new test pins hot crates at opt-level 3 for prototype and release.

## Results
- `repo limits` on the three files: nothing near or over.
- `repo test-file .../🧪️tests/🟦️.ts`: 20 pass, 0 fail (1064 expects), including the new hot-crate test. Not run: a real wasm build to measure compile memory and runtime gain.
