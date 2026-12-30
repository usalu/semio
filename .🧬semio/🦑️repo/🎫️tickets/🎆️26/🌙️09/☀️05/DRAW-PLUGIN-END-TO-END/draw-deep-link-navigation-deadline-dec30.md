# Draw deep-link recovery on a stalled hosting origin

A controlled tab followed an unmatched Draw deep link to the hosting origin before considering the pinned 404 shell. A loopback server that accepted the request without sending headers prevented the cached shell from appearing.

The worker now gives an unmatched in-scope navigation five seconds to obtain origin headers. It serves the pinned 404 document when the origin returns 404, rejects the request, or misses that deadline. It passes through other timely status codes and preserves the original Request and its redirect settings. This bounds what the user waits for. The worker discards a late response body if headers eventually arrive; the original fetch may remain pending until the browser ends it.

- Staged worker and real loopback transport reproduced the blank wait. Red run `20261230T041955116Z-755-i4gtzy`. The current staged worker serves bytes matching the pinned fallback digest for a stalled route and preserves the tested timely 200 and 503 responses. Worker suite run `20261230T042105592Z-38671-h26i2g`.
- Independent Node test verified the deadline value, preserved navigation Request, and cancellation of the late body. Run `20261230T042105592Z-38672-e7q1zj`.
- Combined startup and worker suites passed 167 tests. The synthetic Vite-built release fixture passed staging, release identity, digest-pinned promotion, installed-byte verification and packaged worker checks. Runs `20261230T042118197Z-45933-yy5mzx` and `20261230T042118205Z-45934-je6tne`.
- Current native Draw producers and the real Chromium run remain queued. This evidence does not establish real-browser navigation compatibility or current production release acceptance.
