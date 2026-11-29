# App window and panel chip audit

## Findings and fixes

| Surface | Violation | Fix |
| --- | --- | --- |
| Docked app windows | The dock reserved an entire strip outside the mounted window. Document views and nested canvases could pick conflicting clearances. | The window fills its dock stack. Documents clear the occupied chip rows. The scroll viewport and edgeless canvas reach both frame edges. |
| Primary, spawned and duplicate app windows | The layout depended on the host path and when a view mounted. | All three hosts use the declared surface kind on first layout. React and native use the same 15-case expectation. |
| Shared horizontal and vertical tabs | Short panels could be smaller than their absolutely positioned tab list. Long lists could extend past their frame. | The list and active content share a grid cell. The list participates in sizing and scrolls within the available space. |
| Desktop panels | A chrome-hosted tab list could widen the title row beyond the panel. The shell cut a polygonal notch to clear the navbar controls. | The tab group shrinks and scrolls inside the panel. The whole rectangular panel clears the measured navbar controls. |
| Mobile panels | A separate tab row occupied space above the scroll viewport. | WindowChrome owns the glass tab group. The scroll viewport fills the panel, with clearance inside its content. |
| Native dock | Corner groups, glass and action hit targets could exceed a short or narrow stack. | Rendering, picking and insertion targets use the visible portion of each group inside its stack. |
| Native panel tabs | Desktop tab paint could be covered by document paint. Mobile and desktop rows could paint an edge or accept input beyond a visible chip. | Panel chips paint over the content, with glass, borders and input bounded to each visible chip. |

The eight edgeless kinds are canvas-2d, world-3d, node-graph, paint-2d, tiled-map, board-2d, icon-render and ink-canvas. The other seven declared kinds reserve clearance for document content. Shell navigation controls belong to their own bar. The terminal renderer already placed tab cells inside their frame.

## Verification

- Chromium measured the rendered dock and app window against the same rectangle, then checked document, scrollable and edgeless content at both frame edges. It also measured narrow horizontal and vertical tab lists, a chrome-hosted desktop panel and the mobile panel viewport. All 30 tests in the browser, shell and panel safe-area run passed.
- The safe-area tests use Three.js rectangle intersections as an independent geometry check. The shared JSON surface fixture covers all 15 declared kinds.
- The focused window suite passed 17 tests and the app surface suite passed two. Scoped type checks passed for five UI files and three app-host files. The host type check also reported 14 diagnostics outside its selection.
- The permanent browser regression passed its scoped TypeScript check. A standalone Rust check executed the production corner and rectangle helpers for 100 combinations of frame size and corner, including empty frames. All passed.
- The Rust compiler parsed all nine changed native files. Full native integration remains unverified. The dock suite stopped in the kernel JSON codec with E0026 and E0609 for `RowAction.pressed` before reaching renderer tests. The current checkout has the field. A fresh dock-and-shell run waited over 1,000 seconds for a 1,536 MB host grant, past the repository’s 300-second wait limit, and was canceled while queued.
