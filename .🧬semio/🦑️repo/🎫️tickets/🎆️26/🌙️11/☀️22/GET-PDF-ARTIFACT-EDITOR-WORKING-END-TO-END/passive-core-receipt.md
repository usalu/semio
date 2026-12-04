# Passive Core Receipt

The official journey uses a page CDP Network session before navigation. For each same-origin editor core request it streams the matching response by request ID, hashing buffered bytes followed by streamed chunks. A receipt requires successful stream setup, HTTP 200, network completion and the expected digest; redirects, disk cache and service-worker responses are refused. The exact expected core roster remains mandatory. This avoids Playwright route fetch and fulfillment of a whole core in memory.

The installed Playwright Chromium protocol definitions declare Network.streamResourceContent and its dataReceived payload. Browser runtime support and delivery from any separate worker target remain to be verified in the official journey; missing or unsupported streams fail closed.

The existing proof-receipt Bun test passed all five cases, and TypeScript transpilation reported zero diagnostics. No browser, graph, Cargo or managed reservation was started for this change.

The English live journey confirmed all five product checks but produced no page-target receipts, demonstrating that worker coverage is necessary. A page-scoped nonflat Target auto-attach now pauses related targets, enables Network on dedicated workers before resuming them, and resumes other targets too. If resume fails it attempts to detach the target. Each worker owns a separate request-ID map; the proof remains false for worker setup errors or missing receipts. The installed protocol definitions describe these commands, while live Chromium behavior remains unverified.

A mock CDP test exercises network setup order and resume on success, setup failure and unrelated targets; it and the receipt fixture test passed. No browser was started for the implementation.
