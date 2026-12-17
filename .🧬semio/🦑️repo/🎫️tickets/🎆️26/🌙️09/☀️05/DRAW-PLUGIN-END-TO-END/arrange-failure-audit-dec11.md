# Arrange Journey Failure Audit

In the fresh `b2f849…` English report, step 31 times out waiting for `[id="action.copy"]` before clicking. The journey does not open the actions pane in that step, so the report establishes a missing or unreachable locator, not a clipboard operation failure. Keyboard clipboard steps 30 and 32 passed.

Step 33 verifies a pasted layer and selection, focuses the drawing composite and sends Delete, then times out with three layers and no selection. Its report does not retain the pre-delete base count, active element or delivered action, so it cannot distinguish selection loss on focus from a failed deletion. Backspace was never reached. A focused rerun should record those observations immediately before and after the key.

Step 43 dereferences a null DOM query before dispatching any synthetic drag event. The test selects the second level-one row without checking it exists or remains materialized after panel switching, so no drop behavior was tested. Step 41's real layer reorder and step 44's malformed drop subsequently passed.

The journey now expands closed action categories before looking for Copy, waits for two top-level drop rows and targets the existing stable row locator, and optionally records Delete counts, focused element and canvas geometry with `DRAW_ARRANGE_DELETE_TRACE=1`. Existing behavior assertions remain. `repo tools exec --light node -- --check` passed; no browser rerun was started.
