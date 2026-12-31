# Draw clipboard source after a denied write

The native browser paste event can carry a current PNG even when the most recent Draw Cut could only reach the retained workspace clipboard. The old guard discarded that event for as long as workspace writes stayed denied. The regression reproduced the dropped files in 20261230T183700197Z-6797-bg000e.

The keyboard shortcut now preserves both sources when it captures usable native data after a denied write. It opens the localized shell choice for the existing document and window, with the retained workspace selection as default. The native files and text remain behind a one-shot token until selection, and this event path does not call the browser permission API. Selecting system data bypasses retained-fragment matching. Selecting retained keeps the internal fragment. Cancel, page navigation or replacement of the original owner retires the captured choice without insertion. Existing denial behavior still handles a shortcut without usable current native data.

The media, one-shot payload, owner-abort and routing-marker suite passed 18 tests in 20261230T183939607Z-64955-pid3nv. The chooser and prior dialog controls passed five focused tests in 20261230T183650354Z-96314-9t6gve. The required-source contract passed in 20261230T184014972Z-1136-2w1m2j. Bun parsed the changed shell binding, input funnel and chooser source in 20261230T184117035Z-65624-x9qv9f. That parse is not a TypeScript typecheck. The mounted command-funnel regression and browser acceptance are pending.

The clipboard implementation uses the existing native paste keyboard path. The current menu paste keeps its prior retained fallback. The host does not attempt to infer whether native clipboard contents are stale when the browser provides no freshness information.
