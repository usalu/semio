# TypeScript surfaces of the cad plugin

Status: all TS suites green; the final full typecheck rerun was stopped by the memory HOLD and is not verified (see Open). Measured on a host at load 25 to 47, so timings are inflated. Not-run is not passed.

## What the TS surface is

- 81 candidate test files under `$P` and `$R/✏️s/🧑‍💻dev/📐️cad` (`typescript-candidates.txt`). The cad-js tests are vitest suites that run through the project target `@semio-tech/cad-js:test` (vitest config `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts`). Plain `bun test` is not their runner.
- All per-file bun results I collected on vitest suites are DISCARDED from this report (the brepjs hang under bun, the "Ran 0 tests" helper files, the semio-session import error before the bindings existed). They measured the wrong runner.

## Current counts

| Check | Result |
|---|---|
| cad-js vitest, final full run, one worker (`typescript-vitest-full6.log`) | 13 of 13 files, 363 of 363 tests passed (81 s). Earlier runs: 361 of 362 (`full4`), 347 of 363 with the affine test at its 5 s default (`full5`). |
| cad-js vitest, previous full run (`typescript-vitest-full3.log`, dev-profile wasm) | 362 tests, 359 passed, 3 failed (all three 5 s timeouts of the semio kernel on the 35 MB dev-profile session wasm). |
| r3f `🧪️chunkkey` (labels in en/de) | 104 of 104 passed |
| `repo typecheck` over `$P` + `$R/✏️s/🧑‍💻dev/📐️cad` (+ changed r3f, session, router files) | Last completed run: 215 files, 3 errors, all in `$A/🚪️io/🧪️tests/🔬️formats/🟦️.ts` (lines 142, 143, 156, literal-typed `expect`). `cad_geometry.js` now exists, so the TS2307 is gone. I fixed the three with `expect<string>` and that file alone typechecks clean (1 file, 0 errors). The full rerun was killed by the memory HOLD. NOT verified as 0 errors over all files. |
| step-session laws (`stepBrowserLaws`, driver `typescript-step-laws.mts`) | passed in 174 ms against the real `cad_geometry` wasm (STEP round trip, volume, isolation, cancelled close, sliced close with `items<=1`). `repo test-file` on the file reports 0 pass, 0 fail because it exports a function and declares no test; it is a driver for the browser/Rust law, not a suite. |
| `repo test-file` router self-test | 29 of 29 passed |
| Storybook cad spec (static build, Playwright in installed Chrome) | 2 of 2, green in 5 of 5 consecutive runs; red against the stock guard |
| cad playground registration | 3 passed |
| vitest routing | 3 passed |
| production-bundle (Vite build contains the assets) | 1 passed |
| layering ownership | 5 passed |

## Root causes found and fixed

1. `repo test-file` routed the cad-js vitest suites plain (bun). The vitest config listed absolute `include` globs, while the router matches them against the file path relative to the config root. Fix: root-relative include and includeSource. Files outside the `✏️s/🧑‍💻dev/📐️cad` tree (the `$A` runtime tests, `🗺️spatial` commit-mesh) had no ancestor project that declares a config, so I added a router-level declaration `vitest.foreignProjects` (schema, policy `🔣️.json`, `🧪️vitest/🟦️.ts`) naming the cad-js project. Test `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🧭️vitest-routing/🟦️.ts` (3 tests): every file the config selects, found by an independent `Bun.Glob` walk, routes to that config.
2. brepjs suite hang under bun: routed plain, so `bun test` created a `Worker` whose failure was never surfaced. Under vitest the suite passes without edits. I kept one real fail-fast gain: `BrepjsWorkerClient` rejects pending requests on worker `error` and `messageerror`. The bun-test detection I tried in `isBrepjsTestRun` is reverted.
3. Missing generated `semio_session.js`: TS2307 and the layering test failed. Owned producer `@semio-tech/s-spatial-kernel-semio-session-rs:wasm`. `repo run` spent 21 minutes reading the graph slice (host load), so I used native cargo plus the pinned wasm-bindgen 0.2.129 (`typescript-session-wasm-native.sh`). I added `dependsOn: ["@semio-tech/s-spatial-kernel-semio-session-rs:wasm"]` to the cad-js `test` target so it is produced zero-touch. The owned target builds with the `prototype` profile (opt-level "s"); my first two native builds used the dev profile (35.3 MB, unoptimized) which made the kernel tests time out. The prototype build (lane B, wasm agent) is 5.0 MB.
4. Storybook cad static build rendered "Missing spatial interaction fixture: primitive.box". `shippedModelDefinitionAssets()` in `$A/✏️editor/⚙️engine/🏃️runtime/🟦️.ts` guarded the globs with `typeof import.meta.glob !== "function"`; in a Vite production bundle that expression is not rewritten, so the bundle got an empty catalog. Fix: the guard is gone; only the missing-glob `TypeError` of non-Vite runtimes yields an empty catalog, every other error rethrows, and a bundler result with zero manifests throws `cad.model-definition-assets-missing`. The story still needs `bootstrapCadModules()` (verified: without it the spec is red). Evidence: red on the stock guard (with and without the story call), green after (5 of 5). Test `✏️s/🧑‍💻dev/📐️cad/🧪️tests/📦️production-bundle/🟦️.ts` builds the runtime with Vite and checks the assets are inlined. Production question: the only importers of the cad TS runtime are the stories and the vitest suites; the OS app bundle does not import it, so no production app shipped an empty catalog. It was the only `typeof import.meta.glob` in the repo (`git grep` on HEAD).
5. Verb-catalog test validated against the wrong schema root (`{ $ref, ...schema }` let the schema's root `$ref` win). Fixed to `{ ...schema, $ref }`.
6. `SemioGeometrySession.close()` (`✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🟦️.ts`) yielded with `setTimeout(0)` after every close step. A box plus one tessellation retains about 7.5k close steps, so close took 17.8 s (each invoke is 1 to 22 ms). It now yields by time slice (8 ms), 125 ms for the same close. Test in the semio kernel suite: a retained session closes in time slices (timers < steps/10). This took the affine conformance test from 91 s to about 9 s at load 32 (about 3.5 s of CPU).
7. Two io-test type errors (`expect` against literal-typed arrays) fixed with `expect<string[]>`.
8. `repo test-file` counted "0 pass, 0 fail" as a pass. A bun run that printed no tests for a file whose source declares tests (a `bun:test`, `vitest` or `node:test` import, or a `test`, `it` or `describe` call) now fails with the new `run.no-tests` message (en and de). Helpers without tests still pass; vitest routes are exempt. Pure helpers `testFileDeclaresTestsV1` and `testFileRanNothingV1` and a unit test in the router self-test. The file is read only when bun printed zero counts, and an unreadable file counts as a helper.
9. Localization: the r3f orbit-view template and layout catalogs (`createOrbitCameraViewTemplates`, `createOrbitCameraViewLayoutDescriptors`) were English-only. They now take a required `language` (`"en"` or `"de"`, no default); a missing German wording throws. The only callers are tests (the display panel does not call them). Test: German catalog has the same ids and arrangements.

## Dev launch path

`repo ./📜️script.ts dev playground cad react prototype` parses to `{variant: "cad", renderer: "react", profile: "prototype"}`. The cad row is declared in `🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml` (app `s.cad.cad@1/*#editor`, react 6020, wgpu 6120, composition `✏️s/🧑‍💻dev/🧩️catalog/🧊️wgpu/🟦️.ts`, `devContribution` `✏️s/🧑‍💻dev/🎭️variants/📐️cad/🧬️schema/🔣️.json`). Test `$P/🗿️artifacts/📐️cad/🧪️tests/🎮️playground-registration/🟦️.ts` (3 tests). The generated catalog contains the cad row; its boot and full closure are `cad` plus the four `cad-extension-*` components. No server was started.

## Open

- Final full `repo typecheck` over all files: rerun stopped by the memory HOLD (`/Users/ueli/t/cad-HOLD`). The only known remaining errors were the three io-test lines fixed above. Rerun `repo typecheck --json --all-errors -- ✏️s/🔌️plugins/📐️cad ✏️s/🧑‍💻dev/📐️cad` after the HOLD to confirm 0.
- The semio affine kernel test: measured by `typescript-affine-timing.mts`, 20 tessellations cost 8.3 s of 9.9 s at host load 27 (about 3 s on an idle host), because the prototype profile has debug assertions and overflow checks. The 5 s default failed it under load, so I gave that one conformance sweep an explicit 30 s timeout (`it(..., 30_000)` in the semio kernel suite). That is a deliberate change, not a weakening: the test still compares every fixture vector with the OpenCascade oracle.
- Not routed: nothing remains outside the cad-js vitest config for the cad TS suites.

## Files changed

- `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts`, `✏️s/🧑‍💻dev/📐️cad/📦️packages/🟦️typescript/📋️project.json`
- `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧱️brepjs/📨️worker-and-kernel/🟦️.ts`
- `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧠️semio/🧪️tests/🧪️semio-tech-cad-js-spatial-kernel-semio/🟦️.ts`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🟦️.ts`
- `$A/✏️editor/⚙️engine/🏃️runtime/🟦️.ts`, `$A/✏️editor/📖️stories/🎭️renderer/🧪️.story.tsx`, `$A/🚪️io/🧪️tests/🔬️formats/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/` (`🔣️.json`, `🧬️schema/🔣️.json`, `🧪️vitest/🟦️.ts`, `🟦️.ts`, `🏃️run/🟦️.ts`, `📖️texts/🔣️.json`, `🧪️tests/🟦️.ts`)
- `🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/` (`📷️camera-view/🟦️.tsx`, `🟦️.tsx`, `🧪️tests/🧪️chunkkey/🎛️gizmo-specs-and-view-templates/🟦️.ts`) and `🧰️framework/📦️packages/🟦️typescript/♾️infinite/🌍️world/🎨️r3f/🟦️.ts`
- New tests with fixtures: `🎮️playground-registration` (`$P/🗿️artifacts/📐️cad/🧪️tests`), `🧭️vitest-routing` and `📦️production-bundle` (`✏️s/🧑‍💻dev/📐️cad/🧪️tests`)
- Ticket scripts: `typescript-session-wasm-native.sh`, `typescript-cad-geometry-wasm-native.sh`, `typescript-storybook-build.sh`, `typescript-playwright-cad.config.ts`, `typescript-static-server.mjs`, `typescript-kernel-timing.mts`, `typescript-cad-closure.ts`, `typescript-story-probe.mts`
- Generated (gitignored): `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/🕸️bindings/`

## Notes

- Playwright's own browser download is absent; the spec ran in the installed Google Chrome (`channel: "chrome"`). I did not download a browser.
- Earlier I used `pkill -f` once with a pattern unique to my own vitest command; nothing else matched. Not repeated.
