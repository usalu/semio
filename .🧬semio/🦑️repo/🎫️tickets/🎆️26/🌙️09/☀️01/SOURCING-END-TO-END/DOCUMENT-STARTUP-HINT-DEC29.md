# Document startup recovery address

The mounted Document Library imported missing read and write helpers. The restored shared storage policy reads a tab's recovery address before the durable browser hint, verifies writes, and retires a stale override when local storage is available. If an uncleared tab hint would still send the user to the wrong document, the write reports failure until that hint can be replaced.

The browser recovery library uses the same policy for its fresh document and retires a newly created entry if neither storage scope can make it the next start. Existing documents are preserved. The session Bun suite passed 17 tests against jsdom storage and the browser recovery jsdom suite passed 18 tests. Startup and recovery on the new native Pages candidate remain pending.

The startup directory now selects an eligible remembered document in one pass and stops reading as soon as it finds it. Without a usable hint it keeps the newest eligible entry in input order for ties. The neutral dataset covers schema filtering, deleted addresses, stable ties and an empty eligible set. Lodash supplies an independent stable-order reference. The instrumented previous implementation read trailing schema fields after the remembered address. The updated 22-test session suite passes with 62 assertions.
