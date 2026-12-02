# Cargo Test-File Deadline Repair

The Terrain worker entered native Cargo compilation with a 900-second declared test budget and 4× stretch. The checkout-test runner capped it at 1,800 seconds because all test-file routes used the shared suite and Bun timeout ceilings. The worker reached 851 of 906 source units before its Cargo child reached the cap. Map timed out in an enclosing original invocation on earlier workers. Neither result reached a native assertion.

The schema now declares a maximum funded wall time for the Cargo test-file route. The callable route derives the requested stretch from the existing clock, caps it at the authored 7,200-second Cargo limit, and uses the same calculation for the remote offer and the local or worker Cargo child. The normal declared budget remains 900 seconds. Cargo can receive 3,600 seconds at 4× or 7,200 seconds at 8×. Go and the suite, Bun, Vitest and oracle routes still use their existing limits. The owned command still observes the smaller of its phase budget and the Original's remaining time. Remote action and capacity waits retain their existing bounds and separate slack.

The offer regression first failed with 1,920,000 ms on the old route, against 3,720,000 ms for the 3,600,000 ms Cargo budget with 120,000 ms slack. After the repair the two new cases, two adjacent remote delivery cases, and the closed policy case passed 5 tests / 73 assertions. The neutral corpus uses SQLite arithmetic as an independent oracle. The policy test independently checked the schema with Ajv, including a missing and out-of-range Cargo ceiling. An attempted broader ungranted run hit host memory pressure and timeouts, then the warden stopped it, so it has no complete verdict. No second broad run was requested while the shell and Hub compilations are active.

This establishes route funding and offer propagation. A fresh fleet run is needed to verify the actual longer compiler duration and collect the GIS package assertions. See [the deadline trace](native-deadline-audit-2026-12-02.md) and [previous fleet attempts](gis-native-fleet-test-audit.md).

The repository strict limits check also passed on the changed test-file sources and policy.
