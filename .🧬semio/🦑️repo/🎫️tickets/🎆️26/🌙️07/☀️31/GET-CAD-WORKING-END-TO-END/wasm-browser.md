# 🌐️ Cad wasm in the browser (agent wasm-browser)

Goal: the cad plugin boots and works in the browser on current source (react, prototype, 127.0.0.1:6020).

## Needs (discovery)
- Plugin `cad` (hub `semio-hub-cad-component`, dir `📐️cad`, consumes `cad.computer`) plus four extensions (`extends = cad`): `cad-extension-aec-building`, `cad-extension-spatial-shape`, `cad-extension-aec-building-structure`, `cad-extension-aec-building-energy`.
- No `cad` dev variant existed (only `koordinator`, which uses the mit-bestand shell). Created `✏️s/🧑‍💻dev/🎭️variants/📐️cad/{🧬️schema,🚀️entry,🏗️builder}` (bim twin, variant id `cad`) and set `devContribution` on the `cad` playground row of `🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml`.
- Generated catalog `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated` was absent. `repo ./🧩️catalog/📣️publication/📜️script.ts generate` needs a script envelope, so `native-generate-catalog.ts` runs the same projection natively. Committed descriptor `🌎️hub/🧩️compositions/📸️remodel/🧩️component/🔣️.json` is invalid (`/manifest/label must be object`, still the string `Remodel`), which aborts the whole generation: the native generator hides that one owner (`HIDE=`). Open: remodel must be re-described by its owner.

## Scripts (this folder)
`native-wasm-build.sh`, `native-generate-catalog.ts`, `native-stage-modules.ts`, `serve-cad-native.ts`, `journey-kit.ts`, `cad-journey.ts`.

## Log
- hub wasm build started (plain cargo, -j 4, /Users/ueli/t/cad-wasm).
- 02:27 hub build 1 failed after ~45 min of crates at `semio-s-artifact-cad-cad-io` (`semio_s_artifact_stdio_dwg_read` unlinked: a peer added the dependency to its Cargo.toml at 02:11 after cargo had read the manifest); retried after the extension builds (one cargo at a time).
- Catalog generated natively (73 plugin crates, cad + four extensions present, `cad` playground row carries the new devContribution).
- 02:50 reordered: after `aec-building` the hub builds first (critical path), then spatial-shape, structure, energy (`chain.sh`).
- Catalog robustness (coordinator ask): `InvalidDescriptorError` (schema) is now a withheld, reported `invalid-descriptor` diagnostic in dev generation (`staleChannel: "exclude"`), and a precise refusal naming plugin and reason in the refusing gate. Files: `🔌️plugin/📇️registry/{🧬️schema,🔎️discovery,📽️projection}/🟦️.ts`; test added in `🔎️discovery/🧪️tests/🟦️.ts`; the test fixture descriptor had a stale string `label` (fixed in `🧫️fixtures/🔣️.json`). Result: `remodel` is withheld with a reason, every other variant generates; `HIDE=` is gone from `native-generate-catalog.ts`. Discovery test file: 14 of 14 pass. The 14th (`source deployment names remain available...`) resolved its emitted imports against the gitignored, absent `registry/🤖️generated/🧩️plugins`; the test now emits against a real temp output root.
- `repo run @semio-tech/s-dev-composition:generate` was attempted: the repo graph run waits on the capacity gate (memory) with the cargo build running, so it was cancelled; whether it supplies the envelope stays unverified (the direct `repo ./script.ts generate` call lacks the envelope).
- journeys split (cad-journey, -editing, -history, -io) from journey-coverage.md; unrun until the hub wasm exists.
- First load (instrumented, en, 6020): ready beacon 9.4 s, Demo document replay finished 31.7 s after navigation (65247 replayed units). Too slow per coordinator; number kept for later.
- Ownership: import/export, viewer and panel journeys moved to the Cad browser io agent; this agent keeps surfaces, editing, history and lane B. The 6020 host must not be restarted or restaged without telling that agent.
