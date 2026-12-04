# Compiler broker shutdown after a nested worker exits

The compiler broker destroyed only sockets that already had a queued or running unit. A connected client with an unfinished protocol frame was absent from those queues. The server could therefore wait for the connection to close without retiring it itself.

Broker shutdown now destroys all accepted sockets. Connection owners are removed when they close. New connections cannot enter a closed broker, and a request that was still estimating its unit as shutdown began stops before requesting capacity. Existing process and request cleanup continues through the socket close handler.

The fixture connects one idle client and one client with an incomplete frame. With the old socket retirement branch selected through the in-memory baseline, the fixture observed a still-unsettled shutdown and failed its 600 ms check. With the current branch, both clients close, neither receives a wire response, and the broker settles. The listener suite passed eight tests with 25 assertions, and the probe and grant-growth suites passed 17 tests with 128 assertions. The fixture compares the neutral connection expectations with an independent SQLite calculation. The first pre-fix process was suspended by the memory guard and later timed out, so the clean in-memory control supplied the red assertion.

This proves a broker shutdown defect. The earlier pane OS sample was unsymbolicated and cannot identify which promise held its frozen orchestrator alive. The active Stdio check has captured root snapshot 59085c63d2a5 and was launched before this source change. No full current native or browser verdict follows from these broker tests. Dev listener probe returned ECONNREFUSED.

