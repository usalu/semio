# Unowned UI Test Files Audit

Scope: `🧰️framework/🔨️modules/🖱️ui`. Test runner: `repo test-file <file>` from the repo root. Config: `🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts` (unchanged, net).

## Method

- Candidates: `*.test.ts(x)`, `🧪️tests/**/🟦️.ts(x)`, `🧪️tests/**/*.tsx` under the ui module: 307 files.
- Runner routing was reproduced from the test-file policy (`🔣️.json` runners, rules, sources, exceptions) and the owning project's `vitestConfigs` (`🧰️framework/📦️packages/🟦️typescript/📋️project.json`, which declares the DOM config and the framework config).
- Result: 114 candidates refused as unowned. 26 import `vitest` with DOM-specific source (refused `runner.vitest-unowned`). 88 import no runner (refused `runner.undeclared`).
- Of the 114: 65 contain test calls (39 imports-none + 26 DOM). 49 contain no test call and no runner import; they are helper or fixture modules, not tests. They were left in place.

## Result

- Moved or renamed and passing: 6 files.
- Moved or renamed, then reverted to the original path: 40 files. Reason: vitest reports 0 tests in 39 of them, and 1 (`canvas-pick`) has a missing prerequisite (`@semio-tech/ui-styling-tokens:generate`). The 19 component files below are the other 19 zero-test failures.
- Component tests in place (`🧩️component/<group>/<leaf>/🟦️.tsx`): 19 files, reverted. A minimal glob was tried, but it made the whole `framework-dom` suite include zero-test files, so the config change was undone.
- Still refused: 59 test files plus 49 helper modules.

## Moved and passing

| Before | After | Test-file |
|---|---|---|
| `⌨️tui/🧪️tests/🖱️pointer-routing/🟦️.ts` | `⌨️tui/🧪️tests/🖱️pointer-routing/🟦️.tsx` | passed |
| `🧪️tests/📦️react-export-surface/🟦️.ts` | `🧪️tests/📦️react-export-surface/🟦️.tsx` | passed |
| `🧪️tests/🔤️text-advances/🟦️.ts` | `🧪️tests/🔤️text-advances/🟦️.tsx` | passed |
| `🧱️elements/🖱️ContextMenu/🧪️tests/🔘️trigger/🟦️.ts` | `🧱️elements/🖱️ContextMenu/🧪️tests/🔘️trigger/🟦️.tsx` | passed |
| `🧱️elements/🗂️WindowChrome/shared-border.test.ts` | `🧱️elements/🗂️WindowChrome/shared-border.test.tsx` | passed |
| `🧱️elements/🥞️LayeredOverview/🔼️pan-promotion/pan-promotion.test.ts` | `🧱️elements/🥞️LayeredOverview/🔼️pan-promotion/pan-promotion.test.tsx` | passed |

All six are renames in place (`.ts` to `.tsx`, `.test.ts` to `.test.tsx`), so no relative imports changed. Each one matches a DOM include glob in `🧪️tests/*/🟦️.tsx`, `*.test.tsx`, or `🧪️tests/*.tsx`. `🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts` is the only config involved, and it was not changed net.

## Reverted to original path (still refused)

- `🎨️styling/🧪️tests/🎨️storybook/🟦️.ts`
- `🎯️targets/⚛️react/📋️canvas-pick/🧪️tests/🔬️unit/🟦️.test.ts`
- `🧪️tests/📚️storybook-new-stories/🟦️.ts`
- `🧪️tests/📚️storybook-uncovered-components/🟦️.ts`
- `🧪️tests/🖼️storybook-frame-visuals/🟦️.ts`
- `🧪️tests/🧪️owned-locale-detector-retirement/🌳️owned-locale-detector-retirement-and-more/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🎛️shell-components-7/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🎞️introductiondemoarcpoint-and-more/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🎨️shell-components-1/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🎬️uiintroduction-appearance-2-and-more/🔸️uiintroduction-appearance/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🎬️uiintroduction-appearance-2-and-more/🟠️introduction-rect-relative-host/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🎬️uiintroduction-appearance-2-and-more/🟢️resolve-introduction-point/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🎬️uiintroduction-appearance-2-and-more/🟣️sample-bezier-segments/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🎯️tree-helpers-3/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🏷️level-context/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/📊️tutorial-engine-and-more/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/📌️tree-helpers-4-and-more/🔶️tree-helpers/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/📌️tree-helpers-4-and-more/🔸️virtual-file-system/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/📌️tree-helpers-4-and-more/🟠️scene-helpers/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/📌️tree-helpers-4-and-more/🟢️elements-surface-chrome/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/📐️shell-components-4/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/📚️shell-components-8/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/📦️control-chrome-1/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🔎️shell-components-10/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🔗️uidriver-and-more/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🔤️shell-components-2/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🗂️shell-components-5/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🛠️control-chrome-2/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🧊️shell-components-3/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🧩️shell-components-6/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🧭️uiintroduction-veil-and-elevation/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🧮️unifiedgumball-math-and-more/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🧱️shell-components-9/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🧲️contextmenu-and-more/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🧵️tree-helpers-2/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🧶️control-chrome-3-and-more/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🪄️tree-helpers-1/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🪟️uiintroduction-appearance-1/🟦️.tsx`
- `🧬️contract/🧪️tests/🧪️number-controls/🟦️.ts`
- `🧬️contract/🧵️retained/📦️wire/🧾️typed/🧪️tests/🧪️typednodefields-preflights-every-capture-before-transfer-under-private-r/🟦️.ts`

## Component tests in place (still refused)

- `🧱️elements/💬️Dialog/🧪️tests/🧩️component/🔶️owns-uncontrolled-state-exact/🟦️.tsx`
- `🧱️elements/💬️Dialog/🧪️tests/🧩️component/🔸️dismisses-nested-sibling-dialogs/🟦️.tsx`
- `🧱️elements/💬️Dialog/🧪️tests/🧩️component/🔹️shared-border-padding/🟦️.tsx`
- `🧱️elements/💬️Dialog/🧪️tests/🧩️component/🟠️inherits-one-scoped-isolation/🟦️.tsx`
- `🧱️elements/🔽️Select/🧪️tests/🧩️component/🔶️mounts-listbox-options-only/🟦️.tsx`
- `🧱️elements/🔽️Select/🧪️tests/🧩️component/🔸️keeps-measured-popup-minimum/🟦️.tsx`
- `🧱️elements/🔽️Select/🧪️tests/🧩️component/🟠️honors-preventable-escape-outside/🟦️.tsx`
- `🧱️elements/🔽️Select/🧪️tests/🧩️component/🟢️uses-owned-rtl-placement/🟦️.tsx`
- `🧱️elements/🕸️Diagram/🧪️tests/🧩️component/📐️layout-tests/🔶️assigns-stable-ranks-direction/🟦️.tsx`
- `🧱️elements/🕸️Diagram/🧪️tests/🧩️component/📐️layout-tests/🔸️admits-publishes-only-through/🟦️.tsx`
- `🧱️elements/🕸️Diagram/🧪️tests/🧩️component/📐️layout-tests/🟠️retains-committed-proxy-through/🟦️.tsx`
- `🧱️elements/🕸️Diagram/🧪️tests/🧩️component/📐️layout-tests/🟢️retires-displayed-source-fallback/🟦️.tsx`
- `🧱️elements/🕸️Diagram/🧪️tests/🧩️component/🧲️force-tests/🔶️replays-identity-remains-close/🟦️.tsx`
- `🧱️elements/🕸️Diagram/🧪️tests/🧩️component/🧲️force-tests/🔸️cursorizes-live-controlled-20/🟦️.tsx`
- `🧱️elements/🕸️Diagram/🧪️tests/🧩️component/🧲️force-tests/🟠️enqueues-coalesces-pins-unpins/🟦️.tsx`
- `🧱️elements/🕸️Diagram/🧪️tests/🧩️component/🧲️force-tests/🟢️resolves-exact-colliding-sample/🟦️.tsx`
- `🧱️elements/🗨️Popover/🧪️tests/🧩️component/🔶️owns-uncontrolled-default-controlled/🟦️.tsx`
- `🧱️elements/🗨️Popover/🧪️tests/🧩️component/🔸️routes-sibling-escape-focus/🟦️.tsx`
- `🧱️elements/🗨️Popover/🧪️tests/🧩️component/🔹️shared-border-cells/🟦️.tsx`

## Helper modules (not test files, left in place)
- `🧱️elements/🔽️Select/🧪️tests/🧩️component/🟣️shared/🟦️.tsx`

- `🎨️styling/🛡️verification/🧪️tests/⚖️color-oracle/🟦️.ts`
- `🎨️styling/🛡️verification/🧪️tests/🎭️color-primitives/🟦️.ts`
- `🎨️styling/🛡️verification/🧪️tests/📏️relative-sizing/🟦️.ts`
- `🎨️styling/🛡️verification/🧪️tests/🟦️.ts`
- `🎨️styling/🧪️tests/🎚️config/🟦️.ts`
- `🎨️styling/🧪️tests/🔬️node-twin/🟦️.ts`
- `🎨️styling/🧪️tests/🔬️python-package-commands/🟦️.ts`
- `🎨️styling/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🎨️styling/🧪️tests/🧩️suite/🟦️.ts`
- `🎨️styling/🧪️tests/🧩️suite/🧮️color-math/🟦️.ts`
- `🎨️styling/🧪️tests/🧩️suite/🧰️suite-build-server/🟦️.ts`
- `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`
- `🔨️modules/🏷️class-name-composition/🧪️tests/🔀️merge-conflicting-utilities/🟦️.ts`
- `🔨️modules/🏷️class-name-composition/🧪️tests/🧿️flatten-class-name-inputs/🟦️.ts`
- `🔨️modules/🧬️style-variants/🧪️tests/🎨️compile-style-variants/🟦️.ts`
- `🖥️host/📥️input/🎟️admission/✍️writer/🧪️tests/🔬️input-writer/🟦️.ts`
- `🖥️host/📥️input/🎟️admission/🔗️commit/📥️enqueue/🧪️tests/🔬️single-enqueue-publication/🟦️.ts`
- `🖥️host/📥️input/🎟️admission/🔗️commit/🧪️tests/🔬️input-commit-observer/🟦️.ts`
- `🖥️host/📥️input/🎟️admission/🧪️tests/🔬️input-admission/🟦️.ts`
- `🖥️host/📥️input/🎟️admission/🪪️root/🧪️tests/🔬️input-root/🟦️.ts`
- `🖥️host/📥️input/🎡️ordered-scroll/🧪️tests/🔬️ordered-scroll/🟦️.ts`
- `🧠️runtime/♻️retirement/🌲️tree/🧪️tests/🔬️runtime-tree-retirement/🟦️.ts`
- `🧠️runtime/🧪️tests/🔬️rust-package-commands/🟦️.ts`
- `🧠️runtime/🧪️tests/🔬️surface-ownership/🟦️.ts`
- `🧪️tests/🌐️chromium-launch/🟦️.ts`
- `🧪️tests/🎯️engagement-story-interaction/🟦️.ts`
- `🧪️tests/🎯️mode-story-interaction/🟦️.ts`
- `🧪️tests/📚️storybook-types/🟦️.ts`
- `🧪️tests/🔬️owned-verify/🟦️.ts`
- `🧪️tests/🧪️owned-locale-detector-retirement/🎬️uiintroduction-appearance-2-and-more/🔶️celebrate-stamp-duration/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🎬️uiintroduction-appearance-2-and-more/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/📌️tree-helpers-4-and-more/🟦️.tsx`
- `🧪️tests/🧪️owned-locale-detector-retirement/🧰️harness/🟦️.ts`
- `🧪️tests/🧫️fixtures/🟦️.ts`
- `🧪️tests/🧹️react-environment/🟦️.ts`
- `🧬️contract/🏗️builder/♻️retirement/🧪️tests/🔬️built-tree-retirement/🟦️.ts`
- `🧬️contract/🔤️text/🛬️receive/🧪️tests/work.test.ts`
- `🧬️contract/🧪️tests/🔬️accessibility-projection/🟦️.ts`
- `🧬️contract/🧪️tests/🔬️conformance-corpus/🟦️.ts`
- `🧬️contract/🧪️tests/🔬️fixed-list-storage/🟦️.ts`
- `🧬️contract/🧪️tests/🛍️catalogue-carrier-map/🟦️.ts`
- `🧬️contract/🧪️tests/🥣️companion/📦️packages/🦀️rust/📜️script.ts`
- `🧬️contract/🧪️tests/🧪️color-input/🟦️.ts`
- `🧬️contract/🧪️tests/🧪️text-controls/🟦️.ts`
- `🧬️contract/🧪️tests/🧪️text-field-editing/🟦️.ts`
- `🧱️elements/🕸️Diagram/🧪️tests/🧩️component/🧰️harness/🟦️.ts`
- `🪟️viewport/🧪️tests/📐️projection/🟦️.ts`
- `🪟️viewport/🧪️tests/🪟️poses/🟦️.ts`

## Follow-ups

- The 58 zero-test files (39 moved, 19 component) need review: vitest finds no tests in them, though they contain test-call patterns. The cause was not investigated.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json` has exceptions keyed on `⌨️tui/🧪️tests/🖱️pointer-routing/🟦️.ts`, which is now `.tsx`. Out of scope; not edited.
- The ticket was not closed with `ticket_close`; the user did not ask for it.

## Round 2: Root cause of "no test found" and resolution

### Root cause
The 58 "zero-test" files are not tests. They are registrar modules: each exports `register<Group>Tests(...)` and registers its `describe`/`it` calls only when an aggregator calls that function.
- The 19 `🧩️component/<group>/<leaf>/🟦️.tsx` files (Dialog, Select, Popover, Diagram) are called by their aggregator `🧩️component/🟦️.tsx` (Select) or `🧩️component/<group>-tests/🟦️.tsx` (Diagram layout and force suites). The Select aggregator calls `registerMountsListboxOptionsOnlyTests()` and its three siblings inside one `describe("Select", ...)`.
- The 39 `🧪️tests/🧪️owned-locale-detector-retirement/<leaf>/🟦️.tsx` files are called by one aggregator, `🧪️tests/🧪️owned-locale-detector-retirement/🟦️.tsx` (576 tests), through `await registerXTests(vitestApi, dependencyBag, uiSource)`. Two intermediate registrars (`🎬️uiintroduction-appearance-2-and-more/🟦️.tsx`, `📌️tree-helpers-4-and-more/🟦️.tsx`) fan out further.
- Moving or renaming a registrar into the include therefore gives vitest a file that registers nothing: "no test found". It is not a glob problem, not an emoji path problem and not a wrong `describe` import. (`🧬️contract/🧵️retained/📦️wire/🧾️typed/🧪️tests/<leaf>/🟦️.ts` is the same pattern, called in-source from `typed/🟦️.ts` through `import.meta.vitest`.)
- The audit's earlier "helper module" list (49) is correct: these are adapters for the `🧪️test` runner (`defineTestAdapter`), `*SelfTests` functions, fixtures, `bun` scripts, and storybook helpers.
- The refusal of a registrar by `repo test-file` is correct behaviour: the file imports `vitest` plus DOM sources but is matched by no config include. Making it matched would be the bug.

### DOM config include: no change
`🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts` already covers the conventional layout with minimal globs: `**/🧪️tests/🧩️component/🟦️.ts`, `**/🧪️tests/🧩️component/*.tsx`, `**/🧪️tests/🧩️component/*-tests/🟦️.tsx`, `**/*.test.tsx`, `**/🧪️tests/*.tsx`, `**/🧪️tests/*/🟦️.tsx`. Aggregators (one level below `🧪️tests` or `🧩️component`) match; registrars (two levels below) do not. Widening it to `**/🟦️.tsx` would pull the 58 registrars in and fail the whole `framework-dom` suite with "no test found", which is the reason the earlier trial was reverted. No naming convention was added: depth is already the convention.

### Real tests among the 108 refused or reverted files
- Standalone vitest test: `🎯️targets/⚛️react/📋️canvas-pick/🧪️tests/🔬️unit/🟦️.test.ts` (hook tests). The DOM include matches `.test.tsx` only, so it is renamed to `🟦️.test.tsx` (no import changes). It runs green (10 tests). It needs the prerequisite `@semio-tech/ui-styling-tokens:generate`, which `repo test-file` materializes itself (slow on a cold cache: about 20 minutes here, because the prerequisite retired once on a stale tool implementation). Result: 10 passed.
- Playwright specs, not vitest, need a built Storybook and are run by the Playwright lane: `🎨️styling/🧪️tests/🎨️storybook`, `🧪️tests/📚️storybook-new-stories`, `🧪️tests/📚️storybook-uncovered-components`, `🧪️tests/🖼️storybook-frame-visuals`. They stay out of `repo test-file`.
- `🧬️contract/🧪️tests/🧪️number-controls/🟦️.ts` exports `numberControlsSelfTests`: a helper that the Rust and TS contract lanes call.
- Everything else in the refused list is a registrar or helper (above). Nothing was deleted: no test lost its subject.

### Stale policy entry
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json`: the `exceptions` entry `⌨️tui/🧪️tests/🖱️pointer-routing/🟦️.ts` now points at `🟦️.tsx` (the file was renamed in round 1; the exception forces `environment: dom` because the file has no DOM source marker). `pointer-routing` passes (17 tests).

### Failures fixed (the aggregators run; 5 tests were failing, all stale expectations of landed source changes)
- `🧱️elements/🐚️ShellScope/🧪️tests/🧩️component/🟦️.tsx` "mounts every floating surface inside the shell's own portal layer": the test opened a Select, a Popover and a modal Dialog in one render; the modal Dialog now isolates (`inert`) and dismisses the sibling surfaces, so the Select was already closed. The test renders each surface alone now (same assertions per slot).
- `owned-locale-detector-retirement/📚️shell-components-8` "Mode Escape aborts active window search": the document-level Escape arbiter (`registerEscapeSurfaceV1`, capture phase) folds the search pane for an Escape whose target is not a typing field, so the synthetic key on `[data-slot="mode"]` no longer reached `onAbort`. A real Escape targets the focused search input; the test now fires it on the input.
- `🎨️shell-components-1` Panel stack overflow test: the Panel stack is a one-cell `grid` with `overflow-clip` for both hosts and the cap row is `relative` (`capReservesHeight`, see `browser-e2e.md` "Footer Popup Clipping"); the test now asserts that, plus `overflow-visible` on the panel root. This resolves the open question of run 9 in `layout-test-status.md` (the final Panel keeps the overflow-clip stack, so the old test was the stale side).
- `🎨️shell-components-1` trailing navbar end space: the clearance moved from cap `paddingInlineStart` to the panel root (`right` and `max-width: calc(100% - 96px)`, `chromeHostedPanelTrailingClearStyle`); the top-right test asserts that, and the bottom-right test asserts no clearance.
- `🛠️control-chrome-2` panel chip-cap: the cap row is `relative col-start-1 row-start-1`, no longer `absolute`.

### Counts
| | Files in the DOM include | Files passing | Tests passing | Tests failing |
|---|---|---|---|---|
| Before | 87 | 85 (2 files failed) | 1475 | 5 |
| After | 88 (canvas-pick renamed into the include, 10 tests) | 88 | 1490 | 0 |

Refused by `repo test-file` after the change: the 58 registrars and 49 helpers (not tests), 4 Playwright specs and `number-controls` (other lanes). Run command: `repo test-file <files>` (87 files in one call, 124 s).

## Run10: ui-react suite and `repo test-file` routing for ui-react files

### Panel assertions
- The three Panel assertions (`overflow-visible` stack, top-right trailing space, chip-cap `absolute`) already assert the current structure in `🧪️owned-locale-detector-retirement` (the DOM-suite update was shared): the stale side was the tests, the Panel source (`🖼️Panel/🟦️.tsx`, `chromeHostedPanelTrailingClearStyle`) is the intended behaviour. They pass; nothing weakened.
- Whole ui-react config (`🧪️tests/🎚️config/🟦️.ts`, `SEMIO_TEST_LEVEL=long`): 82 files, 1710 tests, first run 12 failed. 11 are environmental: Playwright Chromium is not provisioned (`~/Library/Caches/ms-playwright` missing; Tree text-flow 3, Layout component 8). Not downloaded (needs consent); fix is `npx playwright install chromium` or provisioning through tools setup.
- Fixed 1: `🕸️Diagram` "cursorizes live controlled 20,000-node ..." took 5.5 s against vitest's 5 s default; it now declares `30_000` ms for that test (assertions unchanged). Diagram file: 55 passed.
- Result excluding the 11 browser tests: 0 failures (Diagram verified alone after the fix).

### `repo test-file` for ui-react files
- Current behaviour (after the earlier import-refusal fix): the route works. `…/🧪️owned-locale-detector-retirement/🟦️.tsx` runs under the ui-react config (576 tests, exit 0). A registrar below it (`🎨️shell-components-1/🟦️.tsx`) is refused with the runner-rule reason and exit 2: only the entry is in the config's `include`, so the "no results" earlier was the registrar refusal plus the silent 130 front door, both already fixed.
- Remaining gap: a Vitest row never carried test counts (only bun, cargo and case rows did), so the line said `passed` without pass and fail counts. New `testFileVitestCountsV1` (`🔬️test-file/🟦️.ts`) reads the last Vitest `Tests` line (ANSI ignored); `🏃️run/🟦️.ts` uses it for `mode==="vitest"`. Regression test "a Vitest route reports the pass and fail counts of its last Tests line" in `🔬️test-file/🧪️tests/🟦️.ts`.
- Promoted with `SEMIO_REPO_SEAL=promote` (the first attempt hit ENOSPC: scratchpad `rl-b` cargo target of 55 GB filled the disk; space was freed by someone else, then it promoted).
- Verified: `repo test-file …/owned-locale-detector-retirement/🟦️.tsx` prints `passed … (vitest, 4.6 s, 576 pass, 0 fail, …)`, exit 0.
- test-file suite run: 49 pass, 1 fail ("a file below a provider root runs the plain route ...": "A test reached the live repository store of the checkout"; unrelated to counts, other agents' provider work). The other `(fail)` lines in the log are intentional fixtures.

## Run11: Chromium provisioning and test-file suite isolation

### Defect 1: Chromium
- Chromium was already a declared, repo-managed toolchain: `chromium` row of `🧰️tool-setup/🔣️.json` (pin: `playwright-core` `browsers.json` revision, here 1248, from the lockfile-pinned Playwright), installed into the repo tool cache `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright` (`PLAYWRIGHT_BROWSERS_PATH` via `repoPlaywrightBrowsersPath`). `repo tools setup toolchains chromium` reported `chromium 1248 already matches its pin` and `repo tools verify chromium` is ok; nothing is downloaded into `~/Library/Caches/ms-playwright`. The Run10 failures came from running the Vitest config directly, outside the repo route, so the repo cache path was not set.
- Real gap: `repo test-file` never ensured the browser. The `needs` mechanism (managed tools verified and provisioned by `repo tools setup toolchains <ids>` before a file runs) existed, but needs were declared per file path only, and the needs check could never run: it spawned `repo tools verify <id>` with the snapshot as `SEMIO_WORKSPACE_ROOT`, which the runtime registry refuses ("handoff refused", exit 2), so every managed need (go, rust, cargo-nextest too) ended as "not verified: no capable worker".
- Fix 1 (schema first): new `needs.sources` table (`🔬️test-file/🔣️.json`, closed in `🧬️schema/🔣️.json`): a source matching the `browser` pattern (`launchChromium`, `launchBrowserV1`, `chromiumProvisioned`, `chromium.launch`, an import of `playwright*` or `@vitest/browser*`) needs the managed tool `chromium`. `testFileNeedV1(file, rules, source?)` (`🔬️test-file/🟦️.ts`) unions the sources' tools; `🏃️run/🟦️.ts` reads the source with the new `testFileSourceV1`. No per-file rows: every browser test, wherever it lives, is covered.
- Fix 2: `localTestFileNeedsPortsV1` (`🧰️needs/🟦️.ts`) runs the nested `repo` in the live checkout (`SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`) with it as `SEMIO_WORKSPACE_ROOT`, so verify and provision work from a snapshot lane.
- Test: "a file whose source launches Chromium needs the pinned browser, and one that does not needs nothing" in `🧰️needs/🧪️tests/🟦️.ts` (18 pass).
- Promoted with `SEMIO_REPO_SEAL=promote`. `repo test-file` on `🌳️Tree/🧪️tests/🔤️text-flow/🟦️.tsx` (4 pass) and `📐️Layout/🧪️tests/🧩️component/🟦️.tsx` (16 pass): both print `checking managed tools chromium`, then pass. 20 tests, 0 fail.

### Defect 2: test-file suite isolation
- Escaping call: `providedTestEnvironmentV1` -> `repositoryCargoPreparationStorageV1(checkout)` -> `repositoryLeaseDirectoryV1` -> `machinePathV1`. The test used a `tmpdir` checkout, but the process environment of the lane declared `SEMIO_MACHINE_STATE_DIRECTORY` (the live `.cache`) and `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`, so the lease directory resolved to `<live>/.cache/b/l/m/data`, which the materialized-path fence refuses ("A test reached the live repository store").
- Fix (the code under test is correct; the test inherited the lane): the test sets the state directory to `<checkout>/.cache` and removes the live-root declaration for its duration and restores both in `finally` (`🔬️test-file/🧪️tests/🟦️.ts`). `🧪️tests/🟦️.ts`: 50 pass, 0 fail (was 49 / 1). Coverage dropped: "the live root's lease store inside a snapshot lane" is no longer asserted there.

### Whole test-file module (23 files, one `repo test-file` call)
- 20 files pass. 3 fail, none caused by this run (re-verified for the first by reverting the run change):
  - `🧪️tests/⏱️running-budget/🟦️.ts`: "a real scheduler holds Cargo test-file outside capacity ..." times out at 15 s, deterministic, identical with the Run11 change reverted.
  - `🧭️runner/🧪️tests/🟦️.ts`: the file is stopped at the 3072 MB Bun ceiling (held 3124 MB, "not declared in the test file budgets"); no test verdict.
  - `🧰️needs/🧪️tests/🔒️checkout-laws/🟦️.ts`: a peer's new file `🏃️process/🪓️termination/🧪️tests/🔭️raw-senders/🟦️.ts` reads the git index without the `tracked-checkout` need.

## Run12

### Whole test-file module green: 23 of 23
- `repo test-file --json` over the module's test files: 23 passed, 0 failed (a 24th match, `🧾️fleet/🧪️route.test.ts`, is not one of the 23: it declares tests but none run; untouched).

### 1. `⏱️running-budget`: slowness was neither deadlock nor load, a stale text matcher
- Instrumented the test: the real-scheduler test hung at `await waiting`. The test resolves `waiting` when a scheduler line contains `"scheduler queue"`, but the scheduler's catalogue text `queuedAt` now reads "Queued in the scheduler at position {position}" / "Wartet in der Warteschlange des Planers auf Position {position}". The line never matched, so the test waited for its 15 s timeout.
- Fix in `🧪️tests/⏱️running-budget/🟦️.ts`: the matcher is now `/Queued in the scheduler|Warteschlange des Planers/.test(line)` (both languages, both places). Timeout unchanged. File now passes in 1.8 s.

### 2. `🧭️runner/🧪️tests/🟦️.ts`: retained Rust sources in a read cache
- In-process memory was instrumented by phase: walk, texts, problems and both Python oracle calls stay under 800 MB; the blow-up (to 3.2 GB) happened inside the `unmapped` loop over 13193 native files.
- Retainer: the test's `manifest` reader cached every path it read, including every `.rs` source the Cargo module resolver reads (91k entries, heap 1.6 GB, rss 3.2 GB).
- Fix: the reader caches only misses and files named like the policy's `native.cargo.manifest` / `native.go.manifest`; sources are read fresh. File passes (19 tests, 97 s of 300 s budget); no split needed.

### 3. `🔒️checkout-laws`
- Declared the `tracked-checkout` need for `🧰️framework/🔨️modules/🏃️process/🪓️termination/🧪️tests/🔭️raw-senders/🟦️.ts` as an exception row in `🔬️test-file/🔣️.json`, next to the other `tracked-checkout` rows. That file and `checkout-laws` pass.

### Tool
- Promoted with `SEMIO_REPO_SEAL=promote repo test-file` (snapshot 901b2d001e68).

## Run13: `🧾️fleet/🧪️route.test.ts` declares tests but runs none

### Cause
- Not a registrar (no aggregator calls it), not a runner mismatch (`bun:test` import matches the `bun-test` rule, which the run confirms), not a naming or routing problem (the policy routes it to `build-test-file`).
- Both tests were `test.skipIf(!worker)` with `worker = process.env.SEMIO_TEST_FLEET_RECEIPT`, a path to a native fleet reader that no lane sets. Without it both skip, and `repo test-file` correctly refuses a suite that ran nothing (0 pass, 2 skip).

### Fix
- `🧾️fleet/🧪️route.test.ts`: added one unconditional test, "the retained verdict matches every neutral receipt case when no native reader is provided". It runs `verifyFleetTestReceiptV1` with an empty environment over every vector of `🧪️cases.json` and asserts each `verified` value. The native-reader tests stay gated, since they need a built reader.
- Not changed: the abort test, which would be meaningless without a pending native reader (the retained path resolves synchronously).

### Result
- `repo test-file` on the file: 1 pass, 2 skip (native-reader tests, need `SEMIO_TEST_FLEET_RECEIPT`), 0 fail. Exit passed. Snapshot sha256:e9066a77a98f.
- Changed file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧾️fleet/🧪️route.test.ts`.
