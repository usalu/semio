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

## Full run

Run: `repo test-file --json` per file, one file per process, sequential. Logs: `🗑️generated/dom-NNN.log` (jsdom set) and `🗑️generated/dom-plain-NNN.log` (plain set); results `dom-NNN.json` / `dom-plain-NNN.json`; indexes `dom-index.txt` / `dom-plain-index.txt`.

Changes made for this run:
- Include glob in `🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts` narrowed to direct `🟦️.ts`, direct `🟦️.tsx`, and `*-tests/🟦️.tsx` suite folders. The `harness/` and `wire-codec-tests/` Diagram helpers now route plain (verified with `--dry-run`). A first attempt (`**/🟦️.tsx`) was too broad: it pulled in case-fixture folders; it is reverted.
- Consequence: 20 case-fixture `🟦️.tsx` files (Dialog 4, Select 5, Popover 3, Diagram layout 4, Diagram force 4; folders named `🔶️…`, `🔸️…`, `🔹️…`, `🟠️…`, `🟢️…`, `🟣️…`) no longer route to jsdom. Of the 80 files run, 24 route plain in total (table below).
- Earlier accidental double runner: two runners wrote into the same result files. Those numbers were discarded; everything below comes from one clean sequential pass.

Totals: 80 files run, 66 passing, 14 failing.
- jsdom route (vitest): 56 files, 54 passing, 2 failing; tests 54 passed, 2 failed.
- plain route (bun, not jsdom): 24 files, 12 passing, 12 failing.

### jsdom route

| # | File | Status | Pass | Fail | First error |
|---|---|---|---|---|---|
| 001 | ui/🔨️modules/🕹️control-keybinding-context/…/🟦️.tsx | passed | 1 | 0 |  |
| 002 | ui/🧱️elements/↕️Collapsible/…/🟦️.tsx | passed | 1 | 0 |  |
| 003 | ui/🧱️elements/⌨️Command/…/🟦️.tsx | passed | 1 | 0 |  |
| 004 | ui/🧱️elements/☑️Checkbox/…/🟦️.tsx | passed | 1 | 0 |  |
| 005 | ui/🧱️elements/✏️Input/…/🟦️.tsx | passed | 1 | 0 |  |
| 006 | ui/🧱️elements/🃏️OverviewCard/…/🟦️.tsx | passed | 1 | 0 |  |
| 007 | ui/🧱️elements/🌳️Tree/…/🟦️.tsx | passed | 1 | 0 |  |
| 008 | ui/🧱️elements/🎚️Slider/…/🟦️.tsx | passed | 1 | 0 |  |
| 009 | ui/🧱️elements/🎛️ToggleGroup/…/🟦️.tsx | passed | 1 | 0 |  |
| 010 | ui/🧱️elements/🐚️ShellScope/…/🟦️.tsx | passed | 1 | 0 |  |
| 011 | ui/🧱️elements/👥️PresenceBar/…/🟦️.tsx | failed | 0 | 1 | AssertionError: expected '' to contain '2px' |
| 012 | ui/🧱️elements/💡️ChromeControlHint/…/🟦️.tsx | passed | 1 | 0 |  |
| 017 | ui/🧱️elements/💬️Dialog/…/🟦️.tsx | passed | 1 | 0 |  |
| 018 | ui/🧱️elements/📋️MenuItem/…/🟦️.tsx | passed | 1 | 0 |  |
| 019 | ui/🧱️elements/📐️Layout/…/🟦️.tsx | passed | 1 | 0 |  |
| 021 | ui/🧱️elements/📑️Tabs/…/🟦️.tsx | passed | 1 | 0 |  |
| 022 | ui/🧱️elements/📨️UIDialog/…/🟦️.tsx | passed | 1 | 0 |  |
| 023 | ui/🧱️elements/📻️TableAvatar/…/🟦️.tsx | passed | 1 | 0 |  |
| 024 | ui/🧱️elements/🔀️Toggle/…/🟦️.tsx | passed | 1 | 0 |  |
| 025 | ui/🧱️elements/🔣️Icons/…/🟦️.tsx | passed | 1 | 0 |  |
| 032 | ui/🧱️elements/🔽️Select/…/🟦️.tsx | passed | 1 | 0 |  |
| 033 | ui/🧱️elements/🕸️Diagram/…/⌨️keyboard-tests/🟦️.tsx | failed | 0 | 1 | TypeError: Cannot read properties of undefined (reading 'domAttributes') |
| 038 | ui/🧱️elements/🕸️Diagram/…/📐️layout-tests/🟦️.tsx | passed | 1 | 0 |  |
| 039 | ui/🧱️elements/🕸️Diagram/…/🟦️.tsx | passed | 1 | 0 |  |
| 044 | ui/🧱️elements/🕸️Diagram/…/🧲️force-tests/🟦️.tsx | passed | 1 | 0 |  |
| 046 | ui/🧱️elements/🖱️ContextMenu/…/🟦️.tsx | passed | 1 | 0 |  |
| 047 | ui/🧱️elements/🖼️Panel/…/🟦️.tsx | passed | 1 | 0 |  |
| 052 | ui/🧱️elements/🗨️Popover/…/🟦️.tsx | passed | 1 | 0 |  |
| 053 | ui/🧱️elements/🥞️LayeredOverview/…/🟦️.tsx | passed | 1 | 0 |  |
| 054 | ui/🧱️elements/🦴️Skeletons/…/🟦️.tsx | passed | 1 | 0 |  |
| 055 | ui/🧱️elements/🧾️Form/…/🟦️.tsx | passed | 1 | 0 |  |
| 056 | ui/🧱️elements/🪜️Stepper/…/🟦️.tsx | passed | 1 | 0 |  |
| 057 | ui/🧱️elements/🪟️Window/…/🟦️.tsx | passed | 1 | 0 |  |
| 058 | renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏯️tool-run-trace/…/🟦️.ts | passed | 1 | 0 |  |
| 059 | renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/…/🟦️.tsx | passed | 1 | 0 |  |
| 060 | renderer/🧑‍🎨engine/🧱️elements/🎓️HubFirstRun/…/🟦️.tsx | passed | 1 | 0 |  |
| 061 | renderer/🧑‍🎨engine/🧱️elements/🎣️suggestion-submenu/…/🟦️.ts | passed | 1 | 0 |  |
| 062 | renderer/🧑‍🎨engine/🧱️elements/🏘️SpaceBrowser/…/🟦️.tsx | passed | 1 | 0 |  |
| 063 | renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📎️local-folders/…/🟦️.tsx | passed | 1 | 0 |  |
| 064 | renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧱️notice-bands/…/🟦️.tsx | passed | 1 | 0 |  |
| 065 | renderer/🧑‍🎨engine/🧱️elements/💬️AgentChatPanel/…/🟦️.tsx | passed | 1 | 0 |  |
| 066 | renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/…/🟦️.tsx | passed | 1 | 0 |  |
| 067 | renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/⏯️tool-run-trace/…/🟦️.ts | passed | 1 | 0 |  |
| 068 | renderer/🧑‍🎨engine/🧱️elements/🔄️ShellSync/…/🟦️.tsx | passed | 1 | 0 |  |
| 069 | renderer/🧑‍🎨engine/🧱️elements/🔎️ShellSearch/…/🟦️.tsx | passed | 1 | 0 |  |
| 070 | renderer/🧑‍🎨engine/🧱️elements/🔐️HubSignIn/…/🟦️.tsx | passed | 1 | 0 |  |
| 071 | renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/⏯️tool-run-trace/…/🟦️.ts | passed | 1 | 0 |  |
| 072 | renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/…/🟦️.ts | passed | 1 | 0 |  |
| 073 | renderer/🧑‍🎨engine/🧱️elements/🚦️AgentPresence/…/🟦️.tsx | passed | 1 | 0 |  |
| 074 | renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏪️time-travel/…/🟦️.tsx | passed | 1 | 0 |  |
| 075 | renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏯️tool-run-panel/…/🟦️.tsx | passed | 1 | 0 |  |
| 076 | renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/…/🟦️.ts | passed | 1 | 0 |  |
| 077 | renderer/🧑‍🎨engine/🧱️elements/🤖️AgentApprovals/…/🟦️.tsx | passed | 1 | 0 |  |
| 078 | renderer/🧑‍🎨engine/🧱️elements/🤖️AgentDelegations/…/🟦️.tsx | passed | 1 | 0 |  |
| 079 | renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/…/🟦️.ts | passed | 1 | 0 |  |
| 080 | renderer/🧑‍🎨engine/🧱️elements/🧵️TaskManager/…/🟦️.tsx | passed | 1 | 0 |  |

### plain route (not jsdom)

| # | File | Status | Pass | Fail | First error |
|---|---|---|---|---|---|
| 001 | ui/🧱️elements/💬️Dialog/…/🔶️owns-uncontrolled-state-exact/🟦️.tsx | passed | 1 | 0 |  |
| 002 | ui/🧱️elements/💬️Dialog/…/🔸️dismisses-nested-sibling-dialogs/🟦️.tsx | passed | 1 | 0 |  |
| 003 | ui/🧱️elements/💬️Dialog/…/🔹️shared-border-padding/🟦️.tsx | passed | 1 | 0 |  |
| 004 | ui/🧱️elements/💬️Dialog/…/🟠️inherits-one-scoped-isolation/🟦️.tsx | passed | 1 | 0 |  |
| 005 | ui/🧱️elements/📑️Tabs/…/boundary.tsx | failed | 0 | 1 | ReferenceError: document is not defined |
| 006 | ui/🧱️elements/🔽️Select/…/boundary.tsx | failed | 0 | 1 | ReferenceError: HTMLElement is not defined |
| 007 | ui/🧱️elements/🔽️Select/…/🔶️mounts-listbox-options-only/🟦️.tsx | passed | 1 | 0 |  |
| 008 | ui/🧱️elements/🔽️Select/…/🔸️keeps-measured-popup-minimum/🟦️.tsx | passed | 1 | 0 |  |
| 009 | ui/🧱️elements/🔽️Select/…/🟠️honors-preventable-escape-outside/🟦️.tsx | passed | 1 | 0 |  |
| 010 | ui/🧱️elements/🔽️Select/…/🟢️uses-owned-rtl-placement/🟦️.tsx | passed | 1 | 0 |  |
| 011 | ui/🧱️elements/🔽️Select/…/🟣️shared/🟦️.tsx | passed | 1 | 0 |  |
| 012 | ui/🧱️elements/🕸️Diagram/…/📐️layout-tests/🔶️assigns-stable-ranks-direction/🟦️.tsx | failed | 0 | 1 | TypeError: vi.hoisted is not a function. (In 'vi.hoisted(() => ({ props: void 0 }))', 'vi.hoisted' is undefined) |
| 013 | ui/🧱️elements/🕸️Diagram/…/📐️layout-tests/🔸️admits-publishes-only-through/🟦️.tsx | failed | 0 | 1 | TypeError: vi.hoisted is not a function. (In 'vi.hoisted(() => ({ props: void 0 }))', 'vi.hoisted' is undefined) |
| 014 | ui/🧱️elements/🕸️Diagram/…/📐️layout-tests/🟠️retains-committed-proxy-through/🟦️.tsx | failed | 0 | 1 | TypeError: vi.hoisted is not a function. (In 'vi.hoisted(() => ({ props: void 0 }))', 'vi.hoisted' is undefined) |
| 015 | ui/🧱️elements/🕸️Diagram/…/📐️layout-tests/🟢️retires-displayed-source-fallback/🟦️.tsx | failed | 0 | 1 | TypeError: vi.hoisted is not a function. (In 'vi.hoisted(() => ({ props: void 0 }))', 'vi.hoisted' is undefined) |
| 016 | ui/🧱️elements/🕸️Diagram/…/🧲️force-tests/🔶️replays-identity-remains-close/🟦️.tsx | failed | 0 | 1 | TypeError: vi.hoisted is not a function. (In 'vi.hoisted(() => ({ props: void 0 }))', 'vi.hoisted' is undefined) |
| 017 | ui/🧱️elements/🕸️Diagram/…/🧲️force-tests/🔸️cursorizes-live-controlled-20/🟦️.tsx | failed | 0 | 1 | TypeError: vi.hoisted is not a function. (In 'vi.hoisted(() => ({ props: void 0 }))', 'vi.hoisted' is undefined) |
| 018 | ui/🧱️elements/🕸️Diagram/…/🧲️force-tests/🟠️enqueues-coalesces-pins-unpins/🟦️.tsx | failed | 0 | 1 | TypeError: vi.hoisted is not a function. (In 'vi.hoisted(() => ({ props: void 0 }))', 'vi.hoisted' is undefined) |
| 019 | ui/🧱️elements/🕸️Diagram/…/🧲️force-tests/🟢️resolves-exact-colliding-sample/🟦️.tsx | failed | 0 | 1 | TypeError: vi.hoisted is not a function. (In 'vi.hoisted(() => ({ props: void 0 }))', 'vi.hoisted' is undefined) |
| 020 | ui/🧱️elements/🖱️ContextMenu/…/placement.tsx | failed | 0 | 1 | TypeError: vi.stubGlobal is not a function. (In 'vi.stubGlobal("ResizeObserver", class { |
| 021 | ui/🧱️elements/🗨️Popover/…/placement.tsx | failed | 0 | 1 | ReferenceError: HTMLElement is not defined |
| 022 | ui/🧱️elements/🗨️Popover/…/🔶️owns-uncontrolled-default-controlled/🟦️.tsx | passed | 1 | 0 |  |
| 023 | ui/🧱️elements/🗨️Popover/…/🔸️routes-sibling-escape-focus/🟦️.tsx | passed | 1 | 0 |  |
| 024 | ui/🧱️elements/🗨️Popover/…/🔹️shared-border-cells/🟦️.tsx | passed | 1 | 0 |  |

## Fixes

### Routing
- `🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts` include: the direct `🟦️.tsx` entry became direct `*.tsx` (`🧪️tests/🧩️component/*.tsx`). Direct `🟦️.ts`, `*-tests/🟦️.tsx` unchanged. This selects the four named suites `Tabs/boundary.tsx`, `Select/boundary.tsx`, `ContextMenu/placement.tsx`, `Popover/placement.tsx` (verified with `--dry-run`: vitest, `framework-dom`).
- The 20 case-fixture `🟦️.tsx` files (`🔶️…`, `🔸️…`, `🔹️…`, `🟠️…`, `🟢️…`, `🟣️…` folders of Dialog, Select, Popover, Diagram layout/force) are not test files: each only exports a `register…Tests()` function that its suite imports. They stay unselected (running one alone is meaningless; the 8 Diagram ones failed with `vi.hoisted is not a function` for exactly that reason, the harness `vi.mock` is loaded by the suite). The 5 World3dHost `*.test.ts` stay on bun.
- OS config needed no change.

### The 14 failures
- 12 plain-route failures: 8 were the Diagram fixtures above (not tests), 4 were real suites that needed jsdom (`boundary` x2, `placement` x2, 20 tests): fixed by the routing change, all pass unchanged.
- PresenceBar `🧪️tests/🧩️component/🟦️.tsx`: stale test. The avatar ring is painted as an `outline` (not clipped by the shared-border cell, colour plus width, not colour only); the test asserted `style.boxShadow`. Now asserts `style.outline` contains `2px solid`. Component unchanged.
- Diagram `⌨️keyboard-tests/🟦️.tsx`: stale test, import order. The suite imported `Diagram` before the harness, so the harness `vi.mock` of the React Flow host port was not applied and `flowCapture.props` stayed undefined. The harness import is now first (as in the layout and force suites). Component unchanged, all 13 pass.

### Final run
`repo test-file`, one file per process, sequential: 60 test files, 60 passed, 0 failed (all on the jsdom route; includes the 4 newly routed suites). Excluded from the count: 20 fixture helpers (not tests). Total of the earlier 80 = 60 suites + 20 fixtures. Logs: `🗑️generated/fix-run-*.log`, `fix-run-results.txt`.
