# Moving canvas connectors

December 27, 2026

Connector routes resolve free endpoints in world coordinates and attached endpoints against the referenced blocks. The React canvas now moves free points during pointer drags, keyboard nudges and alternate-drag copy previews. The same transform keeps the widget’s serialized state aligned with its projection, and preserves attachment IDs and anchors. WGPU applies the corresponding transform to streamed and committed drafts and to its keyboard events. Note’s authoritative drag and inverse are covered in the connector duplication audit.

The language-neutral fixture records one world-space drag and one keyboard nudge. A mounted React canvas checked the SVG path and the actual commit gesture. The old renderer left the held SVG path at its original coordinates in 20261227T051931133Z-50874-6rsvvk. All 49 focused tests passed in 20261227T052001825Z-54379-lp4amd. The WGPU pointer-stream and keyboard fixture is authored, and Tree-sitter parsed the five corresponding Rust files in 20261227T052134861Z-62371-j5lzea. Native WGPU execution and the added browser release journey are pending.

Expanding the test plan to all mounted InkCanvas suites first exposed 12 failures in three suites under JSDOM without measured viewport dimensions (20261227T052251112Z-71748-blknas). The shared test viewport supplies each suite’s fixture dimensions only to its canvas roots. The commit-isolation test uses a press away from the edge so it exercises commit/cancel without causing auto-pan. Run 20261227T052430811Z-82099-i8hbqk passed all 106 tests in nine suites.

The alternate-drag ghost now draws the proposed dashed connector route using copied blocks for in-selection attachments and live document blocks for external attachments. The mounted test reproduced the missing ghost in 20261227T052708507Z-94660-t1fer6. The 106-test run 20261227T052737982Z-95871-ykgn29 passed, including cancellation with no edit and preservation of the live original.

Mounted alignment and distribution now apply the same free-point displacement as their block geometry, and rotate/resize use the free endpoint’s world transform. The alignment failure was 20261227T052952667Z-2582-o9e5ii and the rotation failure was 20261227T053120988Z-7947-1xxlsu. The 15-degree fixture used an independent complex rotation calculation. All 108 renderer tests passed in 20261227T053159669Z-9846-s7oxtr. WGPU uses the equivalent projections in its live pointer and keyboard routes. The extended native fixture and four changed WGPU sources passed syntax parsing in 20261227T053342912Z-15880-zlj8i4. The connector duplication audit documents authoritative drag and absolute move replay and undo. Exact native compilation and the release browser journey remain pending.

For native renderer drafts, a transformed group now supplies the corresponding draft for each descendant ID to the flattened paint index. This keeps connector endpoints inside a group visible immediately during keyboard edits and live resize/rotation, and avoids transforming the same descendants a second time during a pointer move. A nested keyboard witness is authored. The five updated Rust files passed syntax parsing in 20261227T053641186Z-24022-mm8tp2.


## Source-backed Chromium keyboard probe

Ticket-only `🧪️connector-browser.html`, `🧪️connector-browser.tsx`, and `🧪️connector-browser.mjs` mount the current React canvas using the existing neutral connector fixture, through isolated loopback Vite. Headless Chromium run `20261228T064912004Z-42643-3hram3` passed: F2 focused the start endpoint, real Tab advanced to the end, and Escape returned focus to the connector. One real ArrowRight press emitted exactly one edit, moving the start from (45,110) to (46,110) and leaving the end unchanged. A separate Space press emitted one attachment to the nearby block's west anchor. A read-only composite exposed no endpoint controls. No page errors were recorded.

Run from the repository root with `SEMIO_LANGUAGE=en repo tools exec --light node -- <ticket>/🧪️connector-browser.mjs`. This is a source-backed component check in one headless browser, not a rebuilt release, real assistive technology or a release gate. The fixture closes its own browser and server.

## Keyboard end ownership

Selected, unlocked author connectors expose individually named start and end controls. Enter or F2 focuses the start, Tab reaches the end, arrows move that end while leaving the other unchanged, and Shift uses the existing larger canvas step. Space attaches the focused end to the nearest eligible painted target inside the normal snap tolerance. Escape cancels a held draft and returns focus to the connector. Locked connectors and reader mode expose no controls. Key repeat displays a retained draft and emits one normal update on key release.

A changed owner, projected lock, competing projected connector state, or lost actor selection retires an open keyboard draft before publication. The mounted owner regressions reproduced erroneous updates after both a lock and selection change in 20261228T064906563Z-41399-9850ef; all 192 mounted tests passed in 20261228T065022088Z-56853-48jh4t. The keyboard fixture independently agreed with AJV plus a lodash movement/nearest-anchor oracle in 20261228T064808878Z-29922-de3wdu. Real Chromium source evidence above covers native Tab traversal, one edit, keyboard attachment, Escape and absent viewer controls. The actor race regressions are mounted evidence only. These changes are not in the Pages proof-of-concept artifact.
