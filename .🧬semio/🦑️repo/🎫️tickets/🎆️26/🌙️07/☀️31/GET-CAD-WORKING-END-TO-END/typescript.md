# TypeScript surfaces of the cad plugin

Status: in progress, written while the host was saturated (load 25 to 47) and the session wasm build was paused behind the hub wasm build. Items marked OPEN are not finished or not verified. Not-run is not passed.

## What the TS surface is

- 81 candidate test files under `$P`, `$R/✏️s/🧑‍💻dev/📐️cad` (list: `typescript-candidates.txt`). The cad-js tests are vitest suites. They run through the project target `@semio-tech/cad-js:test` (`repo ./📜️script.ts test`, vitest config `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts`). Plain `bun test` is not their runner.
- Per-file bun results on vitest suites are DISCARDED from this report. This applies to every bun result I got for the brepjs, layering and other vitest-owned files (the bun hang of the brepjs file, the "Ran 0 tests" helper files, the semio-session import error before the bindings existed).

## Root causes found and fixed

1. `repo test-file` routed the cad-js vitest suites "plain" (bun). Cause: the cad-js vitest config listed absolute `include` globs, while the router matches the config's include against the file path relative to the config root. Fix: root-relative include and includeSource (`✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts`). Test: `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🧭️vitest-routing/🟦️.ts` (2 tests pass; fixture `🧫️fixtures/🧭️vitest-routing/🔣️.json`). Known limit (OPEN): suites outside `✏️s/🧑‍💻dev/📐️cad` ancestry (artifact runtime tests under `$A`, `🗺️spatial` commit-mesh) have no ancestor project that declares a vitest config, so `test-file` still routes them plain. They are selected by the config include (the second routing test checks this) and run through the project target.
2. brepjs suite hang under bun: the file was routed plain, so `bun test` created a `Worker` for the kernel (`isBrepjsTestRun` is false under bun) and the worker error was never surfaced, so the suite waited forever (my own run hit its 813 s deadline). Under vitest the suite passes without any edit. I kept one real fail-fast gain: `BrepjsWorkerClient` now rejects pending requests on worker `error`/`messageerror` (`✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧱️brepjs/📨️worker-and-kernel/🟦️.ts`). The bun-test detection I tried in `isBrepjsTestRun` is reverted.
3. Missing generated `semio_session.js` (spatial-kernel session wasm bindings): typecheck TS2307 and the layering ownership test failed. Owned producer: `@semio-tech/s-spatial-kernel-semio-session-rs:wasm` (`✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🏗️build/📜️script.ts`). `repo run` spent 21 min reading the graph slice (host load), so I fell back to native cargo plus the pinned wasm-bindgen 0.2.129 (`typescript-session-wasm-native.sh`). With the bindings in place the typecheck of the session file passes and the layering test passes (5 of 5). I added `dependsOn: ["@semio-tech/s-spatial-kernel-semio-session-rs:wasm"]` to the `test` target of `@semio-tech/cad-js` (`✏️s/🧑‍💻dev/📐️cad/📦️packages/🟦️typescript/📋️project.json`) so the bindings are produced zero-touch.
4. Storybook cad static build rendered "Missing spatial interaction fixture: primitive.box". Cause: `shippedModelDefinitionAssets()` in `$A/✏️editor/⚙️engine/🏃️runtime/🟦️.ts` guarded the globs with `typeof import.meta.glob !== "function"`; in a Vite production bundle that expression is not rewritten, so the bundle got an empty asset catalog. Fix: the guard is gone; only the missing-glob `TypeError` of non-Vite runtimes yields an empty catalog, every other error rethrows, and a bundler result with zero manifests throws `cad.model-definition-assets-missing`. The story also needs `bootstrapCadModules()` (verified: without it the spec is red again), so the call stays in `$A/✏️editor/📖️stories/🎭️renderer/🧪️.story.tsx`.
5. `spatial-kernel/🧠️semio` verb catalog test validated the catalog against the wrong schema root (`{ $ref, ...schema }` let the schema's root `$ref` win). Fixed the order: `{ ...schema, $ref }` (`✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧠️semio/🧪️tests/🧪️semio-tech-cad-js-spatial-kernel-semio/🟦️.ts`). Not yet re-run with a green result (OPEN, see below).

Production question: the only importers of the cad TS runtime are the stories and the vitest suites. The OS app bundle does not import it, so no production app shipped empty assets through that guard. It was the only `typeof import.meta.glob` in the repo (checked with `git grep` on HEAD).

## Results

| Check | Result |
|---|---|
| `repo typecheck` over `$P` (164 files) | 1 error before the bindings (TS2307 semio_session.js). The session file alone passes with the bindings. Full rerun OPEN. |
| cad-js vitest, first full run (13 files) | 345 passed, 5 failed (350). Three files failed. |
| the five failures | label `CBestTigen` and the `>250` count were fixed live by another session (both pass on rerun, 2 of 2 files green); the verb-catalog schema-order bug fixed by me; two semio kernel timeouts (5 s and 60 s) with a debug-profile session wasm (35 MB). |
| layering ownership test (`repo test-file`) | 5 passed |
| cad playground registration test | 3 passed |
| vitest routing test | 2 passed |
| production-bundle test (Vite build contains the assets) | 1 passed |
| Storybook cad spec (static build, Chrome, Playwright) | red twice on the stock guard (with and without the story bootstrap), green after the fix: 2 passed in 5 of 5 consecutive runs |

## Dev launch path

`repo ./📜️script.ts dev playground cad react prototype` parses to `{variant: "cad", renderer: "react", profile: "prototype"}` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts`). The cad row is declared in `🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml` (`variant = "cad"`, app `s.cad.cad@1/*#editor`, react 6020, wgpu 6120, composition `✏️s/🧑‍💻dev/🧩️catalog/🧊️wgpu/🟦️.ts`, `devContribution` `✏️s/🧑‍💻dev/🎭️variants/📐️cad/🧬️schema/🔣️.json`). Tests: `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🧪️tests/🎮️playground-registration/🟦️.ts` (3 tests: the row against an independent `Bun.TOML` reading and `collectPlaygroundCatalog`, the site target `build-cad-site`, the request parse with three refused argv forms, and the `cad.computer` topic consumed by the hub and contributed by the four extensions). The generated catalog contains the cad row; its boot and full closure resolve to `cad` plus the four `cad-extension-*` components (probe `typescript-cad-closure.ts`). No server was started.

## Open

- Optimized session wasm: my two native builds used the dev profile (35.3 MB, identical bytes). The owned target builds with the `prototype` profile (opt-level "s"). The prototype build is queued and paused behind the hub wasm build (coordinator pause); after it finishes I rerun the semio kernel vitest file with the committed timeouts. If it still needs more than the committed timeouts, that is a finding, not a timeout bump.
- Full `repo typecheck` over `$P`, `$R/✏️s/🧑‍💻dev/📐️cad` and `$A` after the bindings; exact current full cad-js vitest counts after the localization changes.
- `repo test-file` still routes `$A`-resident and spatial-module vitest suites plain (see root cause 1).

## Files changed

- `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts`
- `✏️s/🧑‍💻dev/📐️cad/📦️packages/🟦️typescript/📋️project.json`
- `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧱️brepjs/📨️worker-and-kernel/🟦️.ts`
- `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧠️semio/🧪️tests/🧪️semio-tech-cad-js-spatial-kernel-semio/🟦️.ts`
- `$A/✏️editor/⚙️engine/🏃️runtime/🟦️.ts`, `$A/✏️editor/📖️stories/🎭️renderer/🧪️.story.tsx`
- New tests: `$P/🗿️artifacts/📐️cad/🧪️tests/🎮️playground-registration/🟦️.ts` (+ fixture), `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🧭️vitest-routing/🟦️.ts` (+ fixture), `✏️s/🧑‍💻dev/📐️cad/🧪️tests/📦️production-bundle/🟦️.ts` (+ fixture)
- Generated (gitignored): `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/🕸️bindings/` (dev-profile build, to be replaced by the prototype build).

## Notes

- Playwright's own browser download is absent; the spec ran in the installed Google Chrome (`channel: "chrome"`, config `typescript-playwright-cad.config.ts`). I did not download a browser.
- I once used `pkill -f` with a pattern unique to my own vitest command; no other process matched.
