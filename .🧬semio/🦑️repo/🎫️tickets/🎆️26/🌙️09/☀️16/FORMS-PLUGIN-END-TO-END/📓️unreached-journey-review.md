# Review of unreached journey assertions

The old Chromium baseline stopped at optional confirmation-title assertions before the downstream checks. Current source inspection found no definite assertion mismatch: `storedResponses()` selects Responses before exporting JSON, including after reload; the small-results single view constructs answer rows with `try_id(question_id)`; the React tree forwards that record key to its row; and the report formats ranking arrays with ` > ` and date/dateTime values using the fixture’s English/German format. The decimal default confirmation node carries `focusToken=submitted`; `TextView` focuses marked text in its effect and exposes the corresponding keyed element.

This is source review only. It does not establish that the previously unreached browser checks pass, that browser timing is race-free, or that the pending release contains these current sources. No browser job or product change was made.
