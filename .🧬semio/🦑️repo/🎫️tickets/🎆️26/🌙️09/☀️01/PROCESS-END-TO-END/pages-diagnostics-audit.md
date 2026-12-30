# Pages smoke diagnostics

Normal locale runs and the Workshop retry run collect same-origin failed requests, HTTP errors, and page errors. The test server marks its intentional 503 and the retry collector accepts that marker only for the selected part and status; other errors fail. Expected cancellation requires the collector to explicitly mark the actual request and to observe Chromium's aborted error. No current smoke action registers such a cancellation.

The language-neutral cases cover wrong paths, status codes, missing injection markers, cross-origin traffic, and explicitly expected versus unexpected cancellations. A Playwright test exercises actual browser response and failed-request events as an independent oracle.

Validation: `repo tools exec --light bun -- test` passed both focused tests (14 assertions). Playwright confirmed the real `net::ERR_ABORTED` event and distinguishes explicit expected cancellation from unexpected cancellation. The standard repo test-file and typecheck operations did not report progress; blocker g1-m03-580 records the tooling delay. No full candidate was available for acceptance.
