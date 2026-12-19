# Workspace stage waits for ever to grow its reservation on 16 GB workers

## Evidence
`ready-log-workspace.txt` of g1-m07/m11/m14/m15: `run-many: work has to run, waiting 2086s to grow the reservation from 512 MB to 4287 MB: not enough free memory (2438 MB spare above the 3276 MB floor; 3 running, 0 ahead)`; m14 asks 4743 MB with 400-1000 MB spare.

## Root cause
- 4287 MB is the cold default of `run-many` (policy `fixedMegabytes` 1536 + one `build` job of 2751 MB); 4743 MB is the same scaled by the learned ratio. Both stay below the 50 % share cap (6554 MB of 13108 MB), so no clamp applies. The request does carry `minimumMegabytes` 2304.
- The decision (`decideHostCapacityV1`, TS and the Rust queue twin) only let an upgrade (a quiet grant growing into its full request) shrink to its minimum when it was a `graph-plan` (`plan&&` in the shrunk-upgrade branch). The generic `shrinkable` path requires `replaced===undefined`, so a `run-many` upgrade (replaced by its own quiet grant) could only wait for the whole 4287 MB. With graph-service 1536 + worker-status 1024 + a cargo grant 1024-1472 resident beside the 3276 MB floor, 2.3-2.5 GB of spare never reached 3775 MB more, and the wait is unbounded (the past-deadline refusal only fires when interactive services alone keep it from its minimum).

## Fix
- `host-capacity/📏️decision/🟦️.ts` and `📏️decision/🎫️queue/🦀️.rs`: the shrunk-upgrade branch now applies to every upgrade with a declared `minimumMegabytes` (dropped `plan&&`): when the full request does not fit and no pause is active, the upgrade books what fits above the floor and the budget (held + free, never below the minimum, never above the full need) at the minimum jobs, so the run proceeds at 1 job and the build tool plans with the granted jobs (`adoptUpgradedHostPlanV1`). Never swaps: the booking is bounded by free observed and budget room. Message: the existing `upgradedPartly`.
- Not changed: sizing (4287/4743 are not inflated: one job at the cold default or its learned ratio, capped at the share of the host); an upgrade whose minimum 2304 does not fit (m14 with 400-1000 MB spare) still waits for the cargo grant and fails with `growthBlocked` when only services block it.

## Tests
- `🧪️tests/🛟️capacity-starvation`: vectors D (16 GB host, run-many upgrade takes 2724 MB `shrunk` at 5600 MB available; keeps waiting at 4200 MB), schema enum extended.
- `📏️decision/🧪️tests/native-cases.json`: two matching scenarios, checked TS against the Rust evaluator (identical decisions).
