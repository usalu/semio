# Navbar and open panel clearance

The navbar measured its folded panel tab placeholder, but an open chrome-hosted panel occupies its full width over the same band. Its centered controls could therefore fall behind the panel and lose pointer access. The navbar now includes published panel boxes that intersect its band, and clips the centered controls to the widest unoccupied interval. If the controls do not fit, that interval scrolls independently; opening, closing, and resizing panels republishes the bounds.

The Energy browser acceptance scenario opens the artifact panel and uses Playwright to click the menu and verify that it opens. The same geometry registry also covers other open panels and other apps. The live repo typecheck was requested for the changed navbar; it remained pending under local capacity contention during this work.

A Playwright focus probe on the staged site found two unnamed stops: the orbit event-source div and the keyboard-resizable window separator. Orbit now uses the nearest existing focusable ancestor for keyboard and pointer focus, preserving a standalone target when none exists. The separator uses the existing translated resize-window label. The browser scenario checks keyboard stop names; a component assertion also checks the separator's label. The probe additionally observed the canvas as a separate focus stop, which the existing scenario excludes.


### Candidate keyboard inspection

The staged `av` candidate was inspected with actual Tab navigation. `_r_23_` is the horizontal mode-axis `ResizableHandle` (`role=separator`, `tabindex=0`) and has no accessible name; two vertical separators are similarly unnamed. The older orbit event-source div is another unnamed tab stop. This candidate predates the live source fixes: `↔️Resizable/🟦️.tsx` calls the existing localized `ui.shellCommand.windowResize` label, and `♾️infinite/🌍️world/🎨️r3f/🎬️canvas/🟦️.tsx` uses the existing focusable ancestor for keyboard and pointer focus. The pinned source already contains `useLabel` and English/German resize labels. A focused live three-panel render test passed, asserting both focusable separators have nonempty labels. No corrected candidate browser run has been made.
