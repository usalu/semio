# Upgrade union host ownership and ephemeral port

The upgrade runner previously bound fixed loopback port 6363 for every locale and cohort. The focused real-process test held that port and reproduced EADDRINUSE, then started two separate port-zero Pages hosts, observed different kernel-assigned addresses, read each fixture over HTTP and confirmed both were unreachable after stop.

pages-server.mjs reports its actual bound port, host, PID and requested root over its child IPC channel after listen succeeds. upgrade.mjs validates that message from its spawned child before deriving the loopback URL. The kernel selects and retains the socket; no free-port probe and rebind occurs. Loss of the owner IPC channel closes the child host. Startup rejection, malformed readiness and timeout stop and reap the child. Locale cleanup runs on the early failure path as well as after browser context closure and result handling. Optional env allows strict-cohort tests to use a child-specific environment.

Run 20261231T192629731Z-29809-xuh3ir passed four focused tests and twelve assertions, covering the occupied legacy port, two concurrent ephemeral hosts, invalid readiness, readiness timeout and owner disconnection. Run 20261231T192557514Z-23615-u8lahp passed 18 tests and 106 assertions across the earlier focused tests, budget, browser suite and upgrade release checks. Existing standalone pages-server-test and union-server-test passed runs 20261231T192537265Z-19709-i90pdg and 20261231T192541046Z-20474-fyn8qj. These do not prove a candidate browser upgrade.

The 89-file browser suite identity after the host source changes was 4da1be03c56d4407185c6c2bd1461299b10a696f013cc427466d1bb0ecd83e82. No candidate product selection or Pages checkout was changed.
