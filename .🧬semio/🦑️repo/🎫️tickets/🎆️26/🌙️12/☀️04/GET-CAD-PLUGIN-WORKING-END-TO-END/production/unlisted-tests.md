# Test files no config ran (renderer and UI), 26 Dec 2026

Measured in `~/.sbc/w` (v20) with `vitest list --filesOnly` over the four configs of these two packages. 1,173 files look like suites; 263 of those that import vitest were listed by none.

| Outcome | Files |
|---|---|
| green (all tests pass) | 167 |
| red | 26 |
| part of another suite (imported, no tests of its own) | 67 |
| cannot run | 3 |

Done: 151 green or repaired files added to the three configs in `w`, 149 in the live tree (two are red there: `✏️Input/🧪️tests/🪪️autofill`, `🪟️window-host-events/🧪️portal`). The two wgpu files were already listed. Guard: `R/🧪️tests/🧾️suite-guard/` fails when a suite is in no config and not in `🔣️unrun.json` (30 entries in `w`, 94 in the live tree, each with its reason); a listed file that is run again fails too.

Not looked at: the other vitest packages of the repository (48 vitest configs exist) and the bun, playwright and node test files.

## Red, one line each

| File | Failing | Verdict |
|---|---|---|
| `U/🧪️tests/🔤️text-advances/🟦️.tsx` | 1 of 1 | CANNOT RUN: Playwright Chromium not installed |
| `U/🧱️elements/🌈️Surface/🧪️tests/active-subscription.test.tsx` | 1 of 1 | REAL (speed): every surface re-renders when one changes |
| `U/🧱️elements/🌳️Tree/🗜️value-controls/🪝️fit/fit.test.tsx` | 1 of 1 | REAL (speed): tree captions read widths between writes |
| `U/🧱️elements/🖼️Panel/🧪️tests/📐️panel-fold/🟦️.tsx` | 1 of 3 | not examined: AssertionError: expected undefined to be 'min(600px, 45vw)' // Object.is equality |
| `U/🧱️elements/🖼️Panel/🧪️tests/🧩️component/content-width.tsx` | 7 of 8 | not examined: AssertionError: expected 'min(234px, 45vw)' to be 'fit-content' // Object.is equality |
| `U/🧱️elements/🖼️Panel/🧪️tests/🧩️component/header-clipping.tsx` | 3 of 4 | not examined: AssertionError: expected 'relative flex min-w-0 flex-col text-f…' to match /(?:^/\s)overflow-clip(?:\s/$)/ |
| `U/🧱️elements/🧪️NavbarExampleSelect/🧪️tests/🟦️.tsx` | 1 of 7 | not examined: AssertionError: expected null to be '4' // Object.is equality |
| `U/🧱️elements/🪢️SharedBorderRow/frame-law-static.test.ts` | 1 of 2 | REAL (cosmetic): rounded/shadow classes outside content shapes |
| `R/🧪️tests/⌨️keyboard-claim/🟦️.ts` | 3 of 4 | OUTDATED: claimKeyboardEvent / keyboardEventClaimed no longer exist |
| `R/🧪️tests/🎯️grip-focus/🟦️.ts` | 1 of 19 | not examined: AssertionError: expected [] to deeply equal [ 'b.height' ] |
| `R/🧪️tests/👆️long-press-suggestions/🟦️.ts` | 1 of 6 | CANNOT RUN under jsdom: file URL needed |
| `R/🧪️tests/💾️document-status/🟦️.ts` | 2 of 4 | OUTDATED, repaired (status.remote is never null) |
| `R/🧪️tests/💾️media-export-and-natural-files/original-media-source.test.ts` | 3 of 3 | OUTDATED: the draft-export selector and refuseUnboundOriginalText are gone from the wire; their leftovers (draft claim, signed text transfer) have no caller |
| `R/🧪️tests/💾️media-export-and-natural-files/original-text-source.test.ts` | 3 of 3 | OUTDATED, repaired (text is measured by openOriginalTextSource first) |
| `R/🧪️tests/📐️chrome-parity-constants/🟦️.ts` | 2 of 5 | not examined: AssertionError: expected 'import * as React from "../../⚛️react…' not to match /\b(?:max-)?w-(?:\[/\d)/ |
| `R/🧪️tests/🔏️folder-archive-owner/🟦️.ts` | 2 of 7 | OUTDATED, repaired (identity now carries app_instance_id) |
| `R/🧪️tests/🔑️open-secret/🟦️.ts` | 1 of 13 | not examined: AssertionError: expected false to be true // Object.is equality |
| `R/🧪️tests/🚪️program-retirement/🏛️host.tsx` | 3 of 6 | OUTDATED (likely): the host stub lacks a ref close-document now reads |
| `R/🧪️tests/🪟️chrome-frame-laws/🟦️.ts` | 10 of 18 | REAL (cosmetic): 15 radius and 2 shadow classes break the frame law |
| `R/🧪️tests/🫳️node-graph-gestures/🟦️.ts` | 2 of 12 | not examined: AssertionError: expected '//! 🎨️ framework/products/os/modules…' not to contain 'builder.string(Some("operatio |
| `R/🧱️elements/🏛️ShellHost/🍞️transient-notice/🧪️tests/🟦️.tsx` | 1 of 3 | not examined: TestingLibraryElementError: Found multiple elements with the role "alert" |
| `R/🧱️elements/📃️UiDocumentStore/🧪️tests/🧪️suite/🟦️.tsx` | 14 of 216 | not examined: Error: STACK_TRACE_ERROR |
| `R/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/job-activation.test.ts` | 2 of 2 | CANNOT RUN under jsdom: file URL needed |
| `R/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-extent.test.ts` | 8 of 17 | CANNOT RUN under jsdom: its Blob has no slice().arrayBuffer() |
| `R/🧱️elements/🕸️NodeGraph/🧪️tests/🫱️interaction-publication/eval-sync.test.ts` | 3 of 4 | OUTDATED (likely): the fake session lacks setMarksJson |
| `R/🧱️elements/🛠️ShellHelpers/🧪️tests/🎮️gpu-unavailable/🟦️.tsx` | 2 of 19 | REAL: the typed "no graphics" notice is wired to no host or fault boundary; a browser without WebGL gets a generic error |

## Cannot run

- `U/🧬️contract/🧪️tests/♿️control-names/🟦️.ts`: The URL must be of scheme file
- `R/🧪️tests/🎛️platform-prefs/🟦️.ts`: tests skipped, none ran
- `R/🧱️elements/🖼️IconRenderHost/🧪️tests/📤️raster-export/🟦️.ts`: Invariant violation: "new TextEncoder().encode("") instanceof Uint8Array" is incorrectly false
