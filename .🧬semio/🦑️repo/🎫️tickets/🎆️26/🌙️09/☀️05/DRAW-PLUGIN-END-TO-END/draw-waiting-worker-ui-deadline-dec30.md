# Draw recovers when the waiting worker does not answer an update request

The browser tab showed Checking open tabs before updating until the waiting worker sent a response. The worker's own deadline did not help if the browser did not deliver the message or the worker stopped before answering.

The tab now allows a fresh attempt after 35 seconds. It keeps the Reload action present and unavailable during a check so keyboard focus is retained. Refusals carry a request ID and only the active request from the current waiting worker can change its notice. The worker still checks tabs for confirmed saves before activation. A late response does not approve any save.

- The original page could not release a request with no worker response. Red run `20261230T043359689Z-17676-fm1o25`.
- The controlled mounted-UI test now covers the local deadline, single-flight requests, the inactive focused action during a check, rejection of a previous attempt's response, and current worker ownership. Independent Node/JSDOM passed run `20261230T043514347Z-71245-w4t3ze`.
- The full Bun startup and worker suites passed 175 tests, including the packaged worker timeout cases that echo the request ID. The Vite-built release fixture passed release identity, digest-pinned promotion, installed-byte verification and connected packaged boot/worker recovery. Runs `20261230T043504940Z-65088-yn3j48` and `20261230T043504666Z-65090-fqwfvp`.
- The current native release build and Chromium checks remain in host admission. The multiple open tabs scenario still needs real-browser verification on that build.
