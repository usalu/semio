# BIM Untested Owners: Execution Plan (2026-12-05)

Read-only audit. No source file and no git state was changed. Input: `bim-test-target-inventory-dec4.md`.

Shorthand: `M` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `H` = `🌎️hub/🧩️compositions/🏙️bim`, `S` = `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim`, `F` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim`.

Prerequisite for every command: run from `/Users/ueli/Documents/semio` after the native build, with
`export SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache` and `--lang=en` on every `repo` call.

## Corrections to the inventory

1. SUPERSEDED by `bim-test-wiring.md`: the hub `🔬️surface` and `🛂️committed-descriptor` tests and both flow test files ARE wired, as `#[path]` and `include!` modules of their crate libs, so `cargo test -p semio-hub-bim` and `cargo test -p semio-s-plugin-flow-bim` compile them (no `[[test]]` entry needed). Original text: the hub tests are NOT run by `@semio-tech/bim-plugin:test`. `H/📦️packages/🦀️rust/Cargo.toml` has no `[[test]]` entry and the crate has no `tests/` folder, so `cargo test -p semio-hub-bim` never compiles them. The committed-descriptor file has 0 `#[test]` attributes. Treat both as unwired (the same as the flow tests), not as "runs inside bim-plugin:test".
2. The guest wasm is already published and verified (see section 2), so the `bim-plugin:test` run does not need `semio-hub-bim-component:component` to build first.
3. `repo run <target> --dry-run` did not finish within 120 s for `@semio-tech/bim-plugin:test` (the project-graph slice reports "expected 600 s", then the run was SIGTERM'd). Do not use dry-run as a cheap pre-check here.

## 1. Closure size and recorded peaks

Closure = packages reachable from the crate's roots in the workspace `Cargo.lock`, computed by parsing the lock file (upper bound, all features). Bun: the shared `bun.lock` at the repo root has 1901 package entries; the bim scripts share that install, so the Bun closure is not per target.

| Target / binary | Command kind | Cargo closure (pkgs, registry/git) | Recorded peak (MB, assumed unit) | Guest wasm needed |
|---|---|---|---|---|
| `M/👁️viewer` `viewer`, `ifc-energy` | `repo cargo ... test --test <name>` | 1001 (71 registry/git); lock `M/../Cargo.lock` | no crate peak; model compile units 321 to 1944 | no |
| `M/👁️viewer` `ifc`, `ifc4` | same, plus `--features testkit` | same closure | same | no |
| `H` `@semio-tech/bim-plugin:test` | `repo run @semio-tech/bim-plugin:test --exclude-dependencies --lang=en -- quick` (with env below) | 1378 (366 registry/git) | `semio_hub_bim` 1684; `semio_hub_bim_component` 2455 (skipped with the env override) | yes, reuse the published one |
| `H` `@semio-tech/bim-plugin:guest-instance-check` | `repo run @semio-tech/bim-plugin:guest-instance-check --lang=en` (`cache: false`, Chromium) | same workspace as the hub (1378) plus browser and framework-os-dev prepare | as above | yes |
| `S` `@semio-tech/stdio-bim-plugin:test` | `repo run @semio-tech/stdio-bim-plugin:test --lang=en -- quick` | 881 (184 registry/git) | `semio_hub_stdio_bim` 3304 to 6232 (4 records); `repo limits` predicts 5700 vs ceiling 2048, telemetry 3307 vs 1536 | no |
| `F` flow `semio-s-plugin-flow-bim` | none (not wired) | 979 lock pkgs | n/a | no |

Memory notes: `repo limits` on `S/📦️packages/🦀️rust/Cargo.toml` reports two over-limit rows (predicted 5700 MB vs 2048; memory telemetry 3307 MB vs 1536 for 90 s). The stdio peaks are roughly 2 to 4 times the hub peak, which is why stdio is last. `repo limits` on the hub manifest reports zero rows. Units are read as MB from the `repo limits` output. Run the heavy stdio step alone, with `repo capacity status` first.

## 2. Guest wasm status

- Published and verified: `.cache/b/p/m/browser/prototype/component-models/cb01fa1cc0f731e4abd5c3c3/5811e2cf450a7aa7bff6ce6d/📦️component.wasm`, generation `5811e2cf450a7aa7bff6ce6d` (head.json, built 2026-12-05 16:02), 209,393,599 bytes. SHA-256 `484b79dcbd6df265794728bd1e55b54d32d756c2c6c38083243e50afd83b6a16`, matching `🧾️receipt.json` (pluginId `bim`, profile `prototype`).
- Identical copy: `.cache/b/p/m/browser/prototype/native/bim/bim/📦️component.wasm` (same SHA).
- Use it via the existing override in `H/📦️packages/🦀️rust/🪪️guest-digest.ts` (`SEMIO_BIM_GUEST_COMPONENT` must be absolute):
  `SEMIO_BIM_GUEST_COMPONENT=/Users/ueli/Documents/semio/.cache/b/p/m/browser/prototype/component-models/cb01fa1cc0f731e4abd5c3c3/5811e2cf450a7aa7bff6ce6d/📦️component.wasm`
- Without `--exclude-dependencies`, `bim-plugin:test` still forces `semio-hub-bim-component:component` (2455 MB peak, 76 crates in run 6). Only omit it if you want a fresh build.

## 3. Ordered execution plan (lightest first)

Each step: run, record the exit status and the log in `🗑️generated`, then continue. A failure stops only that step.

1. Costs oracle (Python, no Cargo or Bun). Standalone; no `repo` route exists (`oracles.md`).
   `python3 "M/🧪️tests/💰️costs/🐍️.py" check "M/🧪️tests/🧫️fixtures/💡️inferences/💰️costs/🔣️.json"`
   Note: `semio-s-artifact-bim-model-costs` is not in the Cargo.lock, so there is no Rust subject yet. This only checks the fixture.

2. Viewer unit tests (lightest Cargo targets, no testkit):
   `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "M/👁️viewer/📦️packages/🦀️rust/Cargo.toml" --test viewer`
   `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "M/👁️viewer/📦️packages/🦀️rust/Cargo.toml" --test ifc-energy`

3. Viewer IFC tests (need testkit):
   `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "M/👁️viewer/📦️packages/🦀️rust/Cargo.toml" --features testkit --test ifc`
   `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "M/👁️viewer/📦️packages/🦀️rust/Cargo.toml" --features testkit --test ifc4`

4. Hub BIM tests with the published guest (committed-descriptor and surface tests are not included, see corrections):
   `SEMIO_BIM_GUEST_COMPONENT=<absolute path from section 2> repo run @semio-tech/bim-plugin:test --exclude-dependencies --lang=en -- quick`
   Then `long` or `exhaustive` only if quick passes.

5. Hub guest instance check (Chromium editor and viewer against the guest; no cache):
   `repo run @semio-tech/bim-plugin:guest-instance-check --lang=en`

6. Stdio registered surfaces and IFC round trip (memory-heavy; run alone, only after `repo capacity status` shows headroom):
   `repo run @semio-tech/stdio-bim-plugin:test --lang=en -- quick`
   The last attempt exited 101 with no diagnostic. Capture the full log first; if it still exits 101, the binary-level route is `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "S/📦️packages/🦀️rust/Cargo.toml" --test registered_surfaces` (and then `--test ifc_round_trip`), which isolates each binary.

Not in the plan (blocked, no command yet):
- `infer-bim-1-solids-three`, `solids-bim-1-wall-depth-three`: need the Rust subject (`model-rust.md` is missing).
- 190 `mut-any-N` and 13 `*-tests` crates: no consolidated run and no enumerated test names; use `repo test-rust` per crate once the list is produced.

## 4. Coordinator checklist

- Run steps 1 to 3 in parallel only if `repo capacity status` shows headroom for two Cargo compiles; otherwise sequential.
- Do not start step 6 while any other Cargo compile is running (the memory warden has already killed one stdio run).
- Keep the logs under the ticket's `🗑️generated` folder and delete that folder when the ticket closes.

## 5. Run recipes for the wired hub and flow tests (added 2026-12-05)

Run after the native build finishes. Env as in the prerequisite above. See `bim-test-wiring.md` for why these need no `[[test]]` entries.

0. Lock refresh (both locks miss dev-dependency edges, so `--locked` fails). One at a time, before the tests:
   `repo cargo --store=shared --configuration=prototype -- generate-lockfile --manifest-path "🌎️hub/Cargo.toml"`
   `repo cargo --store=shared --configuration=prototype -- generate-lockfile --manifest-path "F/Cargo.toml"`
   Then confirm with `repo limits "H/📦️packages/🦀️rust/Cargo.toml" --lang=en` and the same for `F/📦️packages/🦀️rust/Cargo.toml` (expect no `Cargo.lock lists no such dependency` rows).

1. Flow BIM extension (light; no guest wasm; runs `unit` and `extension-guest-standalone`, 9 tests):
   `repo run @semio-tech/flow-extension-bim-rust:test --lang=en`
   Binary-level fallback: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "F/📦️packages/🦀️rust/Cargo.toml" --lib`

2. Hub BIM surface tests only (no guest needed; skips the committed-descriptor test only if you filter it):
   `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "H/📦️packages/🦀️rust/Cargo.toml" --lib surface_tests`
   Expected: `bim_viewer_never_mutates`, `bim_editor_and_viewer_share_dialect`, and the three sync tests (`bim_catalog_and_plugin_assembly_expose_the_same_document_apps`, `bim_editor_and_viewer_declare_the_same_dialect`, `bim_declares_its_native_codec_and_all_foreign_dialect_hops`).

3. Hub committed-descriptor (needs the guest; same env as step 4 above):
   `SEMIO_BIM_GUEST_COMPONENT=<absolute path from section 2> repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "H/📦️packages/🦀️rust/Cargo.toml" --lib committed_descriptor_tests`
   Or all hub tests together through step 4 of section 3 (`@semio-tech/bim-plugin:test`), which now includes both groups.
