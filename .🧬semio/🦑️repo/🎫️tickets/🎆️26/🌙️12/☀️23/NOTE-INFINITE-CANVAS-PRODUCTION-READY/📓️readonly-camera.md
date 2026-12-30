# Read-only Note camera ownership

The Note viewer has no guest actions. The web canvas previously sent camera packets to its controller anyway, published its position as the shared editor navigator viewport, and let the guest echo timeout expire its pan after a fresh same-document projection. The view and editor also shared a device camera key.

A read-only composite now keeps its camera in the mounted view, uses the projected camera when it opens a different document, and retains independent local navigation across revisions of the same document. Its framing has no editor storage dependency. The editor and navigator keep their existing camera path.

The language-neutral fixture drives a real DOM wheel event in the mounted React canvas, advances the simulated clock past the old echo lifetime, refreshes the projection, and opens a second document in the same view. It checks the CSS transform, the absence of guest commands, the editor storage value, and the mounted editor's navigator viewport identity.

- The pre-fix test lost its pan on the refreshed document. Run `20261228T044010268Z-20014-hi1i47`.
- After the change, all nine mounted test files passed, 136 tests in total. Run `20261228T044039410Z-22468-yrp70y`.
- The published prototype predates this fix. Source-backed browser interaction and the exact release qualification are tracked separately.

The same regression now pans with the keyboard and a single touch drag on the canvas. Its pre-change arrow-key check failed in `20261228T044243545Z-33890-lj0d93`; the full nine-file run passed all 136 tests after adding both routes, `20261228T044303943Z-35841-dz3swu`. Pointer events in this test are synthetic browser DOM events. Preview chrome still goes through the existing native-control routing.

The view now also offers a keyboard-shortcuts button and a sheet specific to navigation. Its English and German descriptions distinguish panning and fitting the canvas from editing. The mounted check validates the accessible names, available keys and restoration of focus on dismissal. The missing-button regression was red in `20261228T044348546Z-39652-shjlgs`. The current nine-file suite passed all 137 tests in `20261228T044546661Z-51643-uji7tl`.

The source-backed Chromium probe in [Locked table preview](📓️locked-table-preview-audit.md) separately verified zoom over the read-only canvas and retention across an explicit same-props rerender without sending guest camera or edit commands. It did not load the final WASI component.

The first-framing hook now resets after a document switch and cancels the previous document's delayed camera publication. The two-document fixture reproduced a newly opened, offscreen canvas failing to frame after wheel input in the previous one. Run `20261228T044728570Z-62097-d08s5d`. The updated hook frames the new document and publishes only its fresh timer, and the nine-file suite passed all 138 tests in `20261228T044751529Z-63972-ekgui2`.

The camera lifetime now also covers the normal editor. A two-wheel test reproduced the prior document's optimistic pan being drawn over the next document and left an older throttled send pending. Red run `20261228T045519364Z-79950-4kmma6`. The camera position, throttling timer, saved viewport and async completion now follow the same mounted document lifetime as edits. The next document starts at its projected position and the old wheel timer cannot send again. The latest nine-file mounted run passed all 141 tests in `20261228T045612617Z-81410-xym6qz`.

Read-only block wrappers can now receive programmatic keyboard focus. The mounted traversal moves to an offscreen block and back, retains the read-only edit policy, and checks the browser's computed accessible description against the viewer's localized instructions. The red check failed to focus the first block in `20261228T050512131Z-25668-d4t4ap`. The full green run passed 147 tests in `20261228T050606950Z-30389-ydv8kv`. A screen reader and the exact built application have yet to exercise this traversal.

Forward Tab now preserves native traversal inside read-only previews with available controls. The mounted check reproduced custom canvas traversal preventing native movement into the enabled download button in `20261228T050758345Z-39858-2gt2b8`. [The browser audit](📓️viewer-focus-browser-audit.md) confirms the expected control receives focus with real keyboard input. Chromium and Firefox Tab enter the file button. WebKit follows its observed native ordering in both the canvas and a plain control comparison: Tab enters audio and Option+Tab enters the file button.

The wheel listener also stays attached during camera redraws. Sixteen pans previously removed and added listeners on each render in `20261228T051101123Z-55629-8rrbxn`. The updated neutral case checks zero rebindings and the exact accumulated view transform. All 149 mounted tests passed in `20261228T051123317Z-57613-pe6cqn`.

## Navigator retirement and stable extents

The navigator used to keep the last editor outline after that viewport was retired, since registry removal did not notify it. The shared viewport regression reproduced a replacement notification without a retirement notification in `20261228T062430620Z-66496-mo85ku`. The registry now notifies only subscribers for the affected viewport and leaves a newer publication alone when an earlier editor retires. The React minimap uses a synchronized snapshot rather than polling every document's updates.

A mounted minimap on 2,500 blocks previously read 60,000 content extent coordinates through 12 camera pans in `20261228T062610088Z-75255-obsyua`. It now combines the current viewport with the cached immutable content bounds. All 12 pans reached the expected outline without rereading content extents. Both focused minimap checks passed in `20261228T062707904Z-80387-85qsdq`. See [camera ownership](📓️camera-owner-isolation.md) for the independent owner-key changes and six mounted ownership tests.

## Navigator accessibility

The navigator exposes a named, focusable application only while paired with an active editor owned by the same document. Standalone and retired navigators expose a named static image with no tab stop or event handlers. A neutral viewer-camera fixture specifies the keyboard command and viewport. The mounted regression failed on the former application role in run 20261228T063658584Z-44374-spnspe. The updated nine-suite mounted run passed all 186 tests, including the static and active keyboard states, in 20261228T063943545Z-58165-qwbbtc.

The owner-isolation suite also verifies that separate ownerless and retired navigators have no tab stop and ignore direct key dispatch. All six cases passed in 20261228T064020333Z-61227-yc1e3s.

## Accessible description ownership

Two simultaneously mounted canvases can reuse the same logical surface ID. Their scope-owned React description IDs now keep the author's canvas instructions and the read-only camera instructions separate, including the lock and selection status nodes. The mounted neutral fixture opens an author and a read-only composite with the same surface identifier, verifies that each description target belongs to that canvas, and reads actual accessible descriptions through dom-accessibility-api. The corrected fixture and all 216 mounted tests passed in 20261228T070939846Z-77717-qnoqzl. An earlier reproduction attempt set a synthetic view mode rather than the real read-only composite mode and was not sufficient as independent regression evidence.
