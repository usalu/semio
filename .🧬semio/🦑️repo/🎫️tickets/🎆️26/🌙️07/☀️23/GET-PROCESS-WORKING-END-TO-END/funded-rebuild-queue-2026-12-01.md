# Funded Rebuild Queue

The native Process descriptor run held 4,096 MB and requested the same reservation at its rebuild boundary. A top-priority WASM request needed another 3,072 MB and could only run after enough memory was released. The queue barrier could keep the already-funded rebuild waiting behind it. The live retry advanced after the WASM request returned to ordinary priority.

The decision now lets a rebuild cross the queue barrier when the active grant retains exactly the requested memory, job count and core count, and the ledger still fully charges that reservation. Genuine growth still queues, and the pressure, swap and load policy still applies. The change is limited to rebuilds with explicit retained reservations.

The regression reproduced the queue refusal before the change. The Gherkin scenario and the SQLite oracle cover the exact reservation, a one-megabyte increase and critical pressure. The decision, upgrade, rebuild gate, in-place growth and backfill suites passed all 67 tests with 5,621 assertions. The native descriptor compile completed and emitted its pair after the running request was demoted. Later invocations pick up the source fix.
