# Control ownership, colour and numeric editing

The editor scope work is documented in [editor ownership](editor-ownership.md), [window ownership](window-ownership.md), [keyboard routing](keyboard-ownership.md) and [document ownership](document-ownership.md). The layout work includes [list areas](list-areas.md), [native grid](native-grid.md) and [palette and tree navigation](palette.md).

## Changes in this pass

- The shared gesture queue coalesces only previews of the active press. It preserves releases, exact edits and cancellations across slow replies. A cancellation discards an unsent preview without inventing a host transaction.
- Retained and declarative controls use the same dispatch hook. A repaint can refresh the callback. A new owner gets a fresh queue, so pending commits cannot move to another document or window. This supports app tools and commands alongside window utilities and actions.
- The ring captures the initiating pointer and handles completion and cancellation locally. Keyboard users can move by arrow or page, or jump to an endpoint. A release from a different pointer cannot finish the edit.
- The shared palette replaces the native colour field in the interpreter and staged arguments. The staged field keeps the original alpha. Typed colour and picker gestures have separate preview and completion handling.
- Steppers use one captured pointer sequence for mouse and touch. A keyboard click takes one step, a hold publishes repeats until the bound, and a release outside the button ends the press. The group holds capture so a button that becomes disabled at the limit cannot lose the release. A completed button step survives cancellation as specified by the shared pointer fixture. For typed input, Enter releases and Escape aborts the preview without moving focus. The same five keyboard sequences now exercise both the stepper and the number field. Touch buttons have a 44 pixel minimum in the Chromium checks.
- Sliders use a single track and value row. The displayed value includes its unit once. Exact entry starts with the numeric part in display units and converts to stored units at commit. Probability measures use whole percentages. The dialog story uses the shared conversion.
- Native slider layout, pointer mapping, edit hit testing, reference and retained paint use the same adjacent track and readout cells. The measured value takes at most half the row. The painter submits one frame and one interior edge to the shared border renderer. The readout switches to a numeric draft during editing.

## Evidence

| Check | Result |
| --- | --- |
| Vitest renderer, controls and forms | 452 passed in 9 files. Includes delayed dispatch, owner changes, ring input, typed colour, staged controls, percentage entry and the shared slider fixture. |
| Vitest UI controls and tree | 61 passed in 6 files |
| Vitest chrome and theme | 23 passed in 2 files |
| Bun contracts | 17 colour tests with 3,178 assertions and 5 ring tests with 26 assertions passed |
| Chromium form probe | Six passes across 168, 320 and 720 CSS pixels with fine and coarse pointers. Checks scrolling, shared edges, both inline directions, 50 cm edited to 75 cm and stored as 0.75, one ring commit and retained half opacity. |
| Chromium palette probe | Six English and German layout cases across 260, 375 and 1080 pixels. Both pointer modes passed. At 375 pixels, shared border SVGs extended half a CSS pixel beyond the scroll area. Chromium reported one clipped pixel with horizontal scrolling disabled. |
| TypeScript | 1,153 selected sources in a 7,938-file program. The same eight diagnostics remain. Six concern utilityGroups and two concern repeatMerges. See [prior generation attempts](document-ownership.md). |
| Earlier editor control checks | controls-check.cjs --browser passed keyboard formatting, inline links, table keys, media ownership and transport, progress cancellation and retry. Both Chromium pointer modes reported zero gaps and zero overflow with 24 and 44 pixel targets. |
| Additional Chromium regression runs | Navigation, table groups, menus, rig, two-board traversal, document widths and scrolling, and graph port forms all passed their existing browser probes. These are isolated mounts. |
| Rust syntax | The installed Tree-sitter Rust grammar parsed all 20 touched Rust sources. This check does not exercise type resolution, rendering or interaction. |

The browser probes mount real components with test substitutes for unrelated shell services. They do not exercise a complete installed editor. Some Vitest suites emitted React act environment and duplicate Three.js warnings. The scenario inputs and browser scripts remain in this folder or beside their test suites.

## Native test selection

The initial repo test request for four included Rust source files exited 2 with zero tests. The runner could not identify Cargo targets for those files. The retry selected the layout, event, control and paint companion crates through their library roots. Run 20261227T115913900Z-22013-czjfwy waited for memory and timed out during snapshot preparation after 300 seconds. There is no native test verdict.

## Follow-up on worker validation

The previously missing engine table-reveal.rs is now present. Both worker locale checks passed on rerun. The direct Bun suite passed four cases and failed its fifth because the owning target supplies SEMIO_SCRIPT_PROVIDERS. The owning worker-cell run 20261227T120151397Z-29940-fs3hna timed out after 300 seconds during graph preparation. Both timed-out runs were confirmed cancelled. The test selection issue for included Rust files was reported to repo.

## Remaining scope

Native and cross-platform behavior needs verification on Windows, Linux, macOS and the devcontainer. Full editor coverage and clean generated bindings remain outstanding. This report covers a subset of the monorepo.
