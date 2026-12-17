# Fleet readiness observation repair

The public fleet diagnostic command imported `FleetObservationError` and `fleetBlockerErrorTextV1` from an observation owner that did not export them. Its current schema and tests also required readiness timestamps, bounded roster observation, and structured unavailable-store errors. The owner now supplies those contracts, uses the declared sidecar freshness window, keeps heartbeat time separate from readiness evidence, and bounds roster traversal while allowing exact worker selection. A stale readiness record cannot report ready.

The existing focused suite went from 1 pass and 4 failures (`20261217T092538756Z-5998-ox44ry`) to 5 passes and 111 assertions (`20261217T092643160Z-7225-itzuz6`), including its Python and SQLite independent checks. The neighboring fleet-status suite `20261217T092653191Z-7392-3717hz` had 48 passes, two skips and four failures outside this observation owner: one seeded lease omission mismatch, two missing retired-cache oracle cases, and an undefined `budgetPolicy.elastic` in cache ledger reporting. Those remain outside this repair.

The live production change is `🚢️fleet-status/🩺️why-not-ready/🟦️.ts` under the repository build library. The Native recovery-file custody problem is separately documented in `recovery-file-collector-custody-dec17.md`; no collector-only exemption was introduced.
