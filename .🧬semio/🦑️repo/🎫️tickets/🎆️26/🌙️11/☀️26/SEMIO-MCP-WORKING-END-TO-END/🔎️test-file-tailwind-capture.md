# test-file refuses the CAD Vitest config (tailwind import) for unrelated files

## Symptom
`repo test-file -- <bun test>` exited 2 with "The Vitest config ../../🧪️tests/🎚️config/🟦️.ts of ✏️s/🧑‍💻dev/📐️cad/📦️packages/🟦️typescript is not loadable: Uncaptured implementation import refused: .../node_modules/@tailwindcss/vite/dist/index.mjs (imported by )".

## Question 1: why was the CAD config loaded at all
`readTestFileVitestOwnersV1` lists the nearest declaring projects and then the `foreignProjects` of the policy (CAD, renderer react, renderer wgpu). A `bun:test` file must never reach the foreign list: `testFileBunSourceV1` (`🔬️test-file/🧪️vitest/🟦️.ts`, fixture `🧪️tests/foreign-projects.json`, case "a bun file reaches no foreign config") switches it off. That exemption landed in the live tree at 11:46.

The failing runs (12:53 and 12:59) did not run the live tree. The build tool runs from a sealed implementation snapshot under promotion rule `explicit` (`🏛️sealed`, `.🧬semio/🦑️repo/⚡️cache/implementation/<entry>/current.json`). The pointer was last promoted before 11:46, so the sealed router still walked the foreign list, loaded the CAD config after the owning project configs did not select the bun file, and tripped over the CAD config. Evidence:
- The same file routes to no foreign project when the live module is driven directly (probe: only the os and framework configs are loaded, the CAD config never is).
- `promotions.jsonl` of every entry shows a promotion by pid 25132 between 12:58 and 13:02; the first run after it (13:02) already passed without any source edit of mine, and every later run passes.
- The earlier sealed code copies under `.cache/f/code` also lack `testFileBunSourceV1`.

So (1) is not a defect of the live router: the live router was already correct, the sealed copy was stale.

## Question 2: why the tailwind import was refused with an empty importer
`@tailwindcss/vite` is imported by the CAD config through `@semio-tech/ui-react/build-tooling`. Vite's `loadConfigFromFile` (runner mode) bundles the config and re-imports its externals by absolute path, so the loader sees an import without importer. Importer-less absolute imports of installed files were not admitted by the stale loader. The 2026-12-07 fix (`RASTER-PLUGIN-END-TO-END/vitest-config-capture-fix-2026-12-07.md`: importer-less admission for files inside a declared package or its dependency closure, fixture `📥️source/🔏️closure/🧪️tests/🧭️sites/`) is in the promoted implementation. After the promotion a real CAD Vitest file (`✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔬️layering/🟦️.ts`) loads the CAD config without refusal and proceeds to its prerequisite materialization (I stopped that run there, the wasm prerequisite build is unrelated).

## Result
No source change was needed; existing language-agnostic fixtures already cover both laws (`🧪️tests/foreign-projects.json`, `🧭️sites` fixture). Temporary debug edits to `🧪️vitest/🟦️.ts` were reverted (file is byte-identical to its state before my work).

`repo test-file --json` after the promotion:
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🧪️tests/📏️file-budget/🟦️.test.ts`: passed (2 pass, 0 fail), run 20261208T120912351Z-42072-jgepfl.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📥️inspection/🧪️tests/🪪️identity/🟦️.ts`: passed, run 20261208T121155415Z-47652-m94uqy.

## Remaining observation
Under promotion rule `explicit` a stale sealed router can run for hours after a fix is in the live tree; the run log did not announce the drift in these runs. Not changed here.
