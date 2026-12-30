# Browser archive writer custody investigation

The full staged-file handoff requires an owner-qualified receipt across the effect, archive capture, worker persistence and signed-actor paths. The current browser lane PUT returns only HTTP-like success; it does not bind an operation or reference to the current document head. Implementing a receipt solely in the lane would therefore assert more than the lane knows. This task did not add such an acknowledgement or change staged-holder retirement.

A separate lifecycle concern exists in createBrowserArchiveLaneV1: watch registers its abort cleanup only after its asynchronously opened store resolves. If a document aborts while that open is pending, the callback returns without releasing its revision entry. An already-started GET may also complete after abort and repopulate the same process-wide revision map. Multiple watchers for the same key share that map, so simply moving the abort handler earlier can erase a newer document session's revision while failing to fence a late read. Correcting this requires an owner-scoped request/watch lifecycle or equivalent generation fencing, with tests for late reads and overlapping sessions; a one-line cleanup is insufficient.

The singleton factory also calls channelOfBrowser() once to check availability and again to pass a channel, leaving the first constructed BroadcastChannel unused. That leak is independent of the committed-head custody gap. The channel fix and its regression are recorded below.

## Channel allocation fix

The counting-constructor test failed before the change with three channels instead of two. The delayed store now creates one channel, closes it and the IndexedDB connection if store initialization fails, and retries with a fresh channel. The supported and absent-channel cases passed in `repo test-file`; the existing archive lane suite also passed. This does not resolve the owner-scoped revision race or the committed-head receipt gap.

## Session-scoped revisions

Three executable regressions failed before the change: cancellation while storage opened still performed a read, an aborted stale read replaced a newer session revision, and aborting one watcher cleared a second watcher’s revision. The lane now requires the document abort signal on requests, keys revisions by that signal, fences reads and writes at asynchronous boundaries and clears only the aborted session. The worker passes its existing document signal, and all discovered factory test callers were migrated. The focused post-change run passed 22 tests across the session, existing archive lane, channel allocation, and edit-while-opening suites. Cancellation cannot roll back a PUT once storage has accepted it; the added in-flight test records this boundary. This is not a committed-head receipt.

The green test receipt is `20261228T174224702Z-26310-2lmb1e`, snapshot `sha256:94f76dd0fee6`. It reports that nine of 19,440 input files changed during the run, so the result applies to that snapshot rather than the entire live tree. The changed source and test inputs for this task are:

- `🏪️store/🌐️browser-store/🛤️archive-lane/🟦️.ts`
- `🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts`
- `🏪️store/🌐️browser-store/🧪️tests/🛤️archive-session.test.ts`
- `🏪️store/🌐️browser-store/🧪️tests/🧫️fixtures/archive-sessions.json`
- `🏪️store/🌐️browser-store/🧪️tests/🛤️archive-lane.test.ts`
- `🏪️store/🌐️browser-store/🧪️tests/🛤️archive-channel.test.ts`
- `💻️os/🧪️tests/🧪️edit-while-opening/🟦️.ts`
