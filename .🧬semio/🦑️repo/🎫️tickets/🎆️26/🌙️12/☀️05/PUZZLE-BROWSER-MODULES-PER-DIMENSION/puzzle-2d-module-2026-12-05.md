# Puzzle Browser Modules Per Dimension, 2026-12-05

Status: DESIGNED, GENERATOR WRITTEN, STATIC DESK-CHECK ONLY. Nothing was compiled, type-checked, run or landed; no stage directory exists yet. `python3 -I puzzle-modules-stage.py --dry` applies every edit in memory against the live files and passes (37 files, 23 edited existing files, 14 new, JSON round-trips, every asserted single match, every referenced path, longest stage path 237 characters). The generator builds `🗑️generated/p` with `repo land checkout` later; that needs the repo tool, so it waits for the Play release (same practice as the Energy stage). Option 2 of `PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY/puzzle-component-carve-2026-12-04.md`.

## What changes
Play loads only `BoardSession` (2D). Its browser module now links only the 2D snapshot crate; 3D and 5D get their own modules that no Play job builds.

| Module | Package / wasm base | Source owner (all under `🌎️hub/🧩️compositions/🧩️puzzle/`) | Links | Consumer |
|---|---|---|---|---|
| 2D | `@semio-tech/puzzle-wasm` / `semio_puzzle` (unchanged name) | `📦️packages/🦀️rust`, component `🧩️component` | `semio-s-artifact-puzzle-2d-snapshot` | Play, Storybook |
| 3D | `@semio-tech/puzzle-3d-wasm` / `semio_puzzle_3d` | `🌐️browser-3d/📦️packages/🦀️rust` (crate `semio-hub-puzzle-3d-browser`) | `semio-s-artifact-puzzle-3d-editor` | Storybook only |
| 5D | `@semio-tech/puzzle-5d-wasm` / `semio_puzzle_5d` | `🌐️browser-5d/📦️packages/🦀️rust` (crate `semio-hub-puzzle-5d-browser`) | `semio-s-artifact-puzzle-5d-host-admission-tests` | Storybook only |

- Component `🧩️component`: `Cargo.toml` dependencies split by target. Browser (`wasm32` and not `p2`): `semio-s-artifact-puzzle-2d-snapshot` plus `getrandom` `wasm_js`. Everything else (p2 plugin lane, host check): the old `semio-hub-puzzle`, `semio-plugin`, `semio-framework-pack`. `🦀️.rs` gates `plugin_exports!` to the non-browser targets and uses `extern crate … as _;` on the browser target (Flow precedent). The p2 plugin lane, its descriptor and ownership fixture are untouched.
- Explicit `getrandom` `wasm_js` is required: in the old link Flow's wasm crate switched it on by feature unification. The 2D closure holds no Flow crate, and the `getrandom_backend="wasm_js"` rustflag then fails without the feature. 3D and 5D carry it explicitly as well.
- Engine catalog: `sourcePackages` gets the two producers; a new `storybookPackages` list (not `packages`) holds their delivery rows, so every Play, renderer and distribution facet, the release-job-order test and the demonstrator are unchanged. New `frameworkOsEngineStorybookDeliveriesV1(productsRoot, mode)` (same row to delivery code, shared helper `deliveryV1`) feeds `.storybook/main.ts`.
- Storybook scopes: `puzzle/2d` unchanged; `puzzle/3d` and `puzzle/5d` load only their own module; the all-stories scope `puzzle` loads all three, serially. `storybookEngineBuildArgumentsV1` already builds `<project>:wasm` per scope.
- TypeScript: new registry and loader `✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/🧵️wasm/🟦️.ts` (`loadPuzzleBrowserModule("2d"|"3d"|"5d")`, one dynamic import per family, init once, failed load forgotten). The three stories drop their copy-pasted untyped loaders and use the real wasm-bindgen declarations. `✏️s/tsconfig.json` gets the two path aliases; hub `package.json` workspaces and `bun.lock` get the two packages.
- Build profile: both new component manifests join `browserLeanManifests` (schema and its fixture), so release browser-module builds use `component-lean` (lto off, 16 CGU) like Flow and the 2D component.
- Registries hand-edited, to be confirmed by their generators: `📋️build-owners.json` (two owners), hub `Cargo.toml` (members, two workspace dependencies), hub `bun.lock`. `🌎️hub/Cargo.lock` is not edited; `repo stage lock` regenerates it.

## Tests (fixture plus oracles)
`🧪️tests/🌐️browser-modules/` (`🔣️.json` fixture, `🧬️schema/🔣️.json`, `🟦️.ts`), target `test-browser-modules` of `@semio-tech/puzzle-plugin` (script route added). Language-agnostic fixture: per module the package, crate, linked crate, bridge files, exact export list, inherited exports, closure members that must and must not be linked, and the stories with the exports they use.
1. Fixture validates against its schema.
2. Component manifests: Bun TOML parse equals `@iarna/toml` parse; browser table, host table, `extern crate`, mount line of the bridge in the linked crate.
3. Bridge exports: anchored regex reader and a line state machine must both give the fixture list (verified by the generator in Python against the live bridge sources: 2D 8, 3D 3, 5D 3 names).
4. Link closures from `🌎️hub/Cargo.lock`: depth-first over the Bun parse and a recursive SQLite query over the `@iarna/toml` parse must agree; present and absent crates per module; lock dependencies of each component equal its manifest tables; Play closure is at least 400 crates smaller than the plugin closure (measured name level cut now: 1664 to 1073, 591). SQL walk checked against the graph walk in Python on four roots: identical.
5. Built `pkg/*.d.ts` (third-party generator output, TypeScript AST) matches the fixture when a build exists.
6. TypeScript consumers: registry specifiers per family, each story loads exactly its family and uses only exports of that module (plus exports of modules it inherits through the closure), and no Play or Puzzle plugin TypeScript names the 3D or 5D package.
7. Release: Play project jobs build only the 2D source owner; catalog rows, project and package names, script literals, tsconfig alias, workspace entry and lean allowlist per module.
Plus extended existing suites: Storybook preparation (SQLite oracle cases and real scope assertions for `puzzle/3d`, `puzzle/5d`, `puzzle`), managed-wasm fixture and integrity test (storybook deliveries, `unmanaged` in Play), browser-lean fixture.

Finding from the closure oracle: the 5D closure contains the 3D editor crate, so the 5D module also exports the three 3D names. The fixture and test model this as inherited exports; it is a consequence of 5D reusing 3D, not a leak into Play.

## Risks to read at verification
- Features no longer unified from 3D/5D crates (`web-sys` and others) may expose a missing feature declaration in the 2D closure; the compile error is loud and local.
- Exports of rlib crates survive through the `extern crate … as _;` link (Flow precedent); check `BoardSession` and `semioSetRuntimeAssets` in the built `.d.ts`.
- `unit-admission` and unit-ceiling history still hold the old `semio_hub_puzzle_component` browser final (6,148 MiB); update after the measurement.
- 5D is a 1,500 crate link; keep it out of any pipeline job, build one module at a time.
- `bun test` is not on PATH here and memory is tight, so none of the new tests ran; the TypeScript files were syntax-checked with the TypeScript transpiler only (0 diagnostics).

## Post-release verification sequence (nothing of this ran)
1. Release finished and no compile running. `python3 -I puzzle-modules-stage.py --dry`, then `python3 -I puzzle-modules-stage.py` (builds `🗑️generated/p`).
2. `repo stage lock <stage>` (hub `Cargo.lock`; confirm `bun.lock` and `📋️build-owners.json` need no further change).
3. `repo stage typecheck <stage>`, then `repo stage test <stage>`: `test-browser-modules`, storybook preparation suite, catalog-integrity, browser-lean profile suite, ownership fixture, Play release-job-order, wasm-package-wrappers. New `pkg/*.d.ts` specifiers resolve only after the first wasm build of each module, as for `@semio-tech/puzzle-wasm` today.
4. `repo limits` on every changed and new path.
5. Timed stage cargo, one compile at a time, `/usr/bin/time -l`, release recipe: the 2D component with the production selection (single-library `--manifest-path` of `🧩️component/📦️packages/🦀️rust/Cargo.toml`, `--lib`, `--target wasm32-unknown-unknown`; `-p` selectors do not select the lean profile). Record the unit record `semio-hub-puzzle-component@semio_hub_puzzle_component|wasm32-unknown-unknown|release+lto-off+cgu-16|cdylib` peak and wall, the largest leaf peak, then the wasm-bindgen process peak (`puzzle-wasm` job through the stage). Then 3D and 5D modules alone for the Storybook budget.
6. Keep rule: every unit and the wasm-bindgen peak under the 16 GB worker budget (previous final 6,536 MiB, wasm-bindgen SIGKILLed after 106 minutes), package exports `BoardSession` and `semioSetRuntimeAssets` unchanged, package smaller than the prior 92,865,701 bytes, Play smoke loads the board.
7. `repo land <stage>`, then refresh the unit-admission measurements.
