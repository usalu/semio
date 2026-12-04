# WGPU Retired Request Replies

A canceled inbound request can leave its due timer for the idle request actor. A reproduced idle timer reply for that request previously faulted the actor and made a subsequent request fail. The request owner now records exact retired IDs only after the initial request submission resolves, within the serialized request turn, before the queued idle drain, and consumes idle responses only when the shared retired-ID owner recognizes them. Unknown future IDs and other unowned idle effects continue to fault. Timer failures are reported once.

The language-neutral concurrent-request fixture includes retired ID 1, unknown ID 99, and an unowned effect. The WGPU owner regression uses the real shared inbound driver and timer queue with a fake actor transport; SQLite independently checks the fixture expectation. The WGPU timer and render-and-turn driver suites passed 36 tests with 223 assertions. Expected error logs arise for the two refusal cases. This does not substitute for mounted WGPU or native build verification.

After the admission refinement, the focused late-reply regression passed again (one test, nine assertions).
