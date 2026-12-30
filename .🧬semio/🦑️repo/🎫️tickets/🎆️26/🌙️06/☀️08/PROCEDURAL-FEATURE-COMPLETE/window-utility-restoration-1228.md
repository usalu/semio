# 2D viewport window utility restoration

The current Board2d session and Canvas2d scene import `🚦️input-order/🖱️viewport/window-utility.ts`, which was absent. Neither active peer owned it. The held fcd cut predates the new shared utility/input-order implementation and does not contain this file, so an exact deleted-file identity could not be established.

The restored shared hook reads `WindowActiveUtilityContext` only for the matching surface, reads its live generation-aware register at input time, and uses the existing scene/fallback precedence. It calls the existing `useHeldViewportInputV1` with the same root barrier and register reader pattern already used in `🖋️InkCanvasHost/🧰️ink-session-state/🟦️.ts:31–41`. This preserves that established live contract, including explicit null selecting the fallback; no unverified historical bytes are claimed.

The separate `window-utility-selection.ts` pure selector and `🧪️tests/window-utility.json` plus schema cover matching and foreign surfaces, unwritten and committed register values, explicit null, scene and fallback. The focused Bun test validated the schema with Ajv and checked nine neutral cases against SQLite: 1 test, 19 assertions, receipt `20261228T090031536Z-35077-pqdzdb`. TypeScript syntax parsing found zero errors in the new hook, selector and test, receipt `20261228T090031565Z-35078-4sm2fw`. This is selection and syntax evidence; mounted pointer replay, a full TypeScript typecheck and browser behavior were not run. No build, compiler or browser was started.

## Mounted hook and input barrier

A focused jsdom/Testing Library test now mounts the actual shared hook with the real `WindowActiveUtilityContext`, active register and root input barrier. It verifies foreign-surface scene fallback, matching inherited window utility, a pointer retained during a pending user command and utility input, and replay at the same coordinate/modifier with the newly committed utility. It also checks explicit cleared utility falls back to `select`. Only the optional outer shell scope is mocked as absent; the root barrier, held viewport input, register and hook are real. Its expected replay is a neutral JSON fixture.

The first run put the context provider below the consumer and failed the test harness; the provider was corrected. The focused Vitest run then passed 1 test, receipt `20261228T090320252Z-44050-uz31xy`, using `window-utility-vitest.config.mjs` in this ticket. No browser, Rust compiler, build or runtime change was needed. This is a jsdom interaction check, not a native/browser acceptance or full typecheck.

## OS owner discovery

The OS package test command uses its own explicit Vitest include list and a supplemental Bun list inside `rest.length === 0`; neither included these co-located files. The jsdom hook test is now in the OS Vitest include list, preserving Vitest file filtering. The neutral Bun/SQLite test is added to the existing unfiltered-only supplemental list, so an unrelated filtered OS test does not run it.

A focused run through the actual OS Vitest configuration with the hook test filename filter passed 1 test, receipt `20261228T091114611Z-69943-yinfyf`. An AST check found exactly one neutral registration inside the unfiltered guard and zero script syntax errors, receipt `20261228T091130076Z-70678-nk3f6i`; the neutral suite had independently passed in `20261228T090031536Z-35077-pqdzdb`. A whole unfiltered OS run, graph, build, Chromium and Cargo were not launched.
