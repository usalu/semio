# Renderer archive and context-menu recovery

The 11:17 source cut contained six newly visible renderer references without their files. The archive import and viewport owner fixtures matched g1-m15 and g1-m17. The viewport event owner and three menu fixtures were recovered from g1-m15. The live scan was expanded to include ignored source paths so it could see every test the immutable cut contained. After recovery it checked 15,392 files with no missing authored import. The only remaining absences were the generated CAD and Flow bindings and an unrelated generated graph test fixture.

I cancelled managed run `20261228T103238925Z-32972-4uvxuj` after discovering those absences in its already recaptured source cut. It exited with code 130 and released its leases. Run `20261228T112134758Z-31871-ulhazg` captured 211,803 files in a consistent source cut at `sha256:d57c83dd4ec7528b5e5e790930a10e07af165bb52301a88c952023ee77cf2ae4`. All ten restored Flow, scheduler and renderer paths exactly match their source receipts in that cut. The command import check passed across 5,264 files. The build remains in graph planning and its tasks execute against the live checkout.

Restoring the fixtures made the World3d held-control suite runnable and exposed 24 failures. The live shell expected menu activation records to supply an owner and a mouse-event acceptance predicate. The older shared menu only provided callbacks. It also activated menu rows on modified Enter and Space, and replay could apply an action after its original document, window or session changed. I reviewed the exact source differences and updated the six related ContextMenu, window chrome and DOM binding files to the newer version shared by both peers. The current menu preserves the owning viewport across its portals, releases modified shortcuts to the app, and rejects a browser-generated click associated with a modified shortcut.

The shared scroll reveal helper now accepts the menu's explicit row and defaults to the current focused descendant for existing callers. The neutral explicit-row case failed at zero against an expected 70-pixel scroll in `20261228T112504139Z-39779-eohcx5` before the repair. All 88 combined viewport, held-control and scrolling tests passed in `20261228T112548005Z-41519-iljre7`. The independent SQLite oracle matched all three scroll vectors. The restored document archive suite passed 20 tests and 39 assertions. An initial archive test invocation lacked a relative path prefix and exited before running a test. The next invocation used the exact file path.

## Window interaction and final component gate

The broadened component suite then passed 266 of 269 cases. The oversized-menu case needed to model scroll dimensions and computed overflow in jsdom. The Search draft case had ignored the fixture's engagement state transitions. After aligning those test inputs, the remaining catalogue-tool case exposed a real window behavior gap.

The window now uses the declared interaction surface for an active tool's value field. Starting the tool folds Actions, moves focus to the same viewport when Actions owned it, and mounts the value field separately from Search. An interaction field without suggestions has textbox semantics. Existing window-scoped input routing and accessible command suggestions remain part of the implementation. All nine component files passed with 269 passing tests in `20261228T113042833Z-52362-lhsy8p`. The independent SQLite oracle matched the six Search draft identities, and Git's whitespace check passed for this batch.

The exact `d57c83dd4ec7` snapshot was independently scanned after capture. It contained all 15,392 source files and had the same three known generated absences, with no missing authored import. The live renderer changes use existing module paths and remain subject to the managed build's normal live execution and final browser acceptance.

## December 28 11:58 UTC browser layout check

The same neutral vectors passed with actual browser layout using an in-memory bundle of the production scroll reveal helper. Managed Chromium 156 and WebKit 27.2 each passed all three vectors. They verify the explicit parent row, the focused row above the viewport and a row owned by another viewport. See [browser layout probe](menu-scroll-focus.browser.ts).

## December 28 12:14 UTC native menu shortcuts

The real-browser probe exposed a Firefox activation that the click modifier filter missed. Ctrl+Enter triggered one menu action in Firefox 157 before the repair. Chromium passed the same case. Menu rows now use focusable menuitem roles with the existing controller handling plain keyboard activation. Pointer and assistive click delivery still reach the row. Releasing modified Space also remains available to the worksheet.

Chromium 156, Firefox 157 and WebKit 27.2 each passed seven native key cases, pointer input, a synthetic assistive click, and submenu navigation. The pointer probe supplies the menu's width and pointer-event classes because it loads the production component without the site's stylesheet. All nine shared component files passed 269 tests after the final change in `20261228T121327359Z-46737-pna362`. Git's whitespace check passed. The source change uses existing paths and imports. [Keyboard browser probe](menu-keyboard.browser.ts) [WAI menu keyboard pattern](https://www.w3.org/WAI/ARIA/apg/patterns/menubar/)

## December 28 12:26 UTC block palette and browser verification

The shared block palette exhibited the same Firefox Ctrl+Enter activation and consumed modified Space releases in Chromium and WebKit. Each palette choice now has an explicit button role, focus behavior and disabled state. Its existing keyboard handler keeps plain activation and leaves modified shortcuts available. Its pointer and synthetic assistive click paths remain covered.

The palette component suite needed the live viewport fixture that accompanied its newer input-order tests. The exact g1-m15 fixture was restored with SHA-256 `8a88b0e35c9c22292ab345de90411d65117c994d3b1443dab3a369e87597f5fd`. The ongoing graph's pinned test module predates that import, so the existing source cut has no missing reference. The broader suite updated its disabled checks to verify the role state, tab order and refused actions. All 283 tests passed in `20261228T122309745Z-67907-vtjtzl`.

The isolated browser harness now mounts the two controls on separate pages and supplies the production chip-height and layout classes it needs. Missing the chip height had left the menu's top coordinate invalid in that fixture. Pinned Chromium, Firefox and WebKit passed the menu and palette key, pointer, synthetic assistive click and submenu checks together. See [keyboard browser probe](menu-keyboard.browser.ts).
