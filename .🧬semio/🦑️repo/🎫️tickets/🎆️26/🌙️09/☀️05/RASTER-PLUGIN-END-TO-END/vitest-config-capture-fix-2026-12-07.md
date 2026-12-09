# Vitest config capture fix (2026-12-07)

## Symptom
`repo test-file` on the icon codegen test printed "The Vitest config ... is not loadable: Uncaptured implementation import refused: .../vite/dist/node/index.js (imported by )" and ran no tests.

## Root cause
Config selection (`🔬️test-file/🧪️vitest/🟦️.ts`, `evaluateSelection`) calls `loadConfigFromFile` from the installed `vite`. It runs inside the sealed Bun loader (`📥️source/🔏️closure/🍞️bun/🟦️.ts`, `build.onResolve`). Three native follow-up resolutions had no admission path there:

1. Importer-less absolute imports of installed files (vite runner externals, and Bun's re-resolution of a declared `import("vite")`): `pendingInstalled` is a per-redirect counter and ran out. Reproduced by the existing fixture case `installed-dynamic` (it failed at baseline with the same text).
2. Importer-less files of installed packages that captured code only reaches transitively (`vite/misc/false.js`, `std-env`).
3. `createRequire(tsconfig.json).resolve(...)` from vite (tsconfig `extends`): the importer is a JSON data file outside the capture, refused as an uncaptured import. The swallowed cause surfaced as "failed to resolve extends".

## Fix (admission stays closed)
- Importer-less imports are admitted only for files inside a package that is declared (installed target with drift check) or in the dependency closure (`dependencies`, `peerDependencies`, `optionalDependencies` of its package.json) of one. Anything else, including repo files and undeclared packages, is still refused.
- A resolution whose importer is an uncaptured `.json` file is admitted (a data file cannot load code; same class as the existing node_modules importer rule).
- `readTestFileVitestOwnersV1` now appends the cause message to the refusal reason, so wrapped errors are no longer hidden.

## Icon test
`metabolism-icon-codegen` was an extracted `registerTests1` helper with no runner import, driven by an in-source block in `📽️projection/🟦️.ts`. It is now a plain vitest file (imports `vitest` and `iconIdToRustVariant`), the in-source block is removed, and the file is listed in `include` of `🧰️framework/🧪️tests/🎚️config/🟦️.ts`.

## Tests
`📥️source/🔏️closure/🧪️tests/🧭️sites/` (language-agnostic JSON fixture plus Bun test):
- the harness now launches the loader through `capturedLoaderArgumentsV1` (the stale `--eval` launch was refused by the hardened loader);
- new cases: declared package by absolute path, importer-less absolute of a declared package, importer-less of a dependency of a declared package (ok); undeclared package by absolute path with and without importer, importer-less outside file (refused with the named import refusal).
