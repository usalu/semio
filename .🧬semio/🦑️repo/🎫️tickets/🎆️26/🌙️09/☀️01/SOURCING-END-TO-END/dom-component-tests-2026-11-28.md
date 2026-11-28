# DOM component tests through `repo test-file`, 2026-11-28

## Route found
`repo test-file` already has a declared Vitest route (`🔬️test-file/🔣️.json` `vitest`, `🧪️vitest/🟦️.ts`): a file no suite owns runs through a Vitest config that the nearest project file lists in `metadata.semio.vitestConfigs` and whose `test.include` selects it. The OS package (`💻️os/📦️packages/🟦️typescript/📋️project.json`) declared only a node config that selects no renderer file, so the two component files fell to the plain bun route (no `document`). The `// @vitest-environment jsdom` docblock is not honoured by plain bun.

## Change
- New `💻️os/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts`: jsdom Vitest config, includes every `🔨️modules/📺️renderer/**/🧪️tests/🧩️component/🟦️.ts|tsx`, reuses the ui-react `🧹️react-environment` setup (ResizeObserver, cleanup).
- Declared in `📋️project.json` `vitestConfigs` (second entry). No marker, no ad-hoc config: dropping a `🧪️tests/🧩️component/🟦️.tsx` under the renderer is enough.
- Test added to `🔬️test-file/🧪️tests/🟦️.ts` (27 pass): both component files are owned by that config (real checkout).
- Deleted `vitest.search.config.ts` (ticket); `visible-labels-2026-11-28.md` still names it as history only.

## Blob MIME mismatch (root cause)
Product `createBufferedDownloadSink` builds `new Blob(blocks,{type:mimeType})`, passing the type through unchanged. Bun 1.4.2 (`repo tools exec bun`) normalises it: `new Blob(["x"],{type:"application/json"}).type` is `application/json;charset=utf-8`; browsers and jsdom keep `application/json`. So it was a runtime artefact of running a browser-contract test under bun, not a product defect. Running in jsdom (the DOM route) removes it; the test is unchanged.

## Results (`repo test-file`)
- ShellHelpers `🧩️component`: 11 of 11 pass (vitest route).
- ShellSearch `🧩️component`: 9 of 9 pass.
- test-file law: 27 of 27 pass.

## Open
Other component files outside `📺️renderer` (e.g. Table `🧩️row-menu`, `@vitest-environment jsdom` docblock) still route plain; their owners need the same declaration in their project.

## All projects

Scope: all 87 `🧪️tests/🧩️component/` files (`find … -name '*.ts*'`). Owner = the project the repo's own routing picks (`repo test-file --json --dry-run`, which walks `projectLocations` `.` and `📦️packages/🟦️typescript` upward and follows `vitestConfigs`); the nearest `📋️project.json` alone is the workspace root for the UI elements, so it does not name an owner.

### Routing before this change
- 22 files, all `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/**`: vitest jsdom via `@semio-tech/framework-os` (`💻️os/📦️packages/🟦️typescript`). Already covered.
- 5 files, `renderer/…/🌐️World3dHost/🧪️tests/🧩️component/*.test.ts` (`marquee-merge`, `left-press-orbit`, `hover-publication-order`, `line-hit`, `grouped-hover`): plain bun. The jsdom include only selects `🟦️.ts|tsx`, and they are pure geometry/logic tests. Left unchanged on purpose.
- 60 files, `🧰️framework/🔨️modules/🖱️ui/**/🧱️elements/**` and `🖱️ui/🔨️modules/🕹️control-keybinding-context`: plain bun. No declared project sat at an ancestor location, so no jsdom config applied (`@vitest-environment jsdom` docblocks are not honoured by plain bun).

### Change
- New `🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts`: copy of the OS jsdom config. Root = `🧰️framework/📦️packages/🟦️typescript`. Include = `🔨️modules/🖱️ui/**/🧪️tests/🧩️component/🟦️.ts|tsx`. Setup = `🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts`. Env name `@semio-tech/framework-dom`.
- `🧰️framework/📦️packages/🟦️typescript/📋️project.json` `metadata.semio.vitestConfigs` now lists `{projectRoot}/../../🧪️tests/🧩️dom-components/🎚️config/🟦️.ts` second.
- Dry-run after the change: the ui component files route `vitest`, owner `@semio-tech/framework` with that config.
- OS project: no change (already declared).
- Other projects: none had uncovered component tests except the framework package above.

### Results (`repo test-file`, one component test per changed project)
- `@semio-tech/framework` `🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🧩️component/🟦️.tsx`: PASS, 75 of 75 tests (vitest, 5.4 s).
- No failing tests in the sampled set.

### Open
- Caveat, not run: the new include also selects `🕸️Diagram/🧪️tests/🧩️component/🧰️harness/🟦️.ts` and `📦️wire-codec-tests/🟦️.ts`, which look like helpers rather than suites. Running the whole folder may report "no tests" for them. Not verified because only one file per project was required.
- The 5 World3dHost `*.test.ts` files stay on plain bun (see above).
