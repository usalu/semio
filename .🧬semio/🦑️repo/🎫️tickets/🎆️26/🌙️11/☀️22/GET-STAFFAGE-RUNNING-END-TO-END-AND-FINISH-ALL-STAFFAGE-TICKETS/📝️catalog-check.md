# Catalog check results (lane sonnet-check-perf)

Command: `check/🟦️.ts --category C --quiet --workers W --memory-mb M` (or `--asset` per asset for vegetation) under `repo capacity run --memory=<grant>`. All 390 catalog assets were checked; every asset passes after the three fixes below.

| Category | Assets | First result | Run (workers, grant) | Wall | Max RSS |
|---|---|---|---|---|---|
| animals | 14 | 14 pass | 4 workers, no memory model | 165 s | 1.30 GB |
| furniture | 39 | 39 pass | 4 workers | 124 s | 1.11 GB |
| appliances | 39 | 38 pass, 1 fail (vacuum-cleaner) | 4 workers | 92 s | 1.05 GB |
| humans | 77 | 76 pass, 1 fail (mobility-scooter-user) | 4 workers, 1500 MB | 1011 s | 1.16 GB |
| components | 58 | 57 pass, 1 fail (used-insulated-copper-coils) | 4 workers, 1500 MB | 268 s | 1.63 GB |
| vehicles | 9 | 9 pass | 4 workers, 1500 MB | 89 s | 1.09 GB |
| machinery | 16 | 16 pass | 1 worker, 1000 MB | 239 s | 0.95 GB |
| houses | 8 | 8 pass | 1 worker, 1000 MB | 4021 s | 1.46 GB |
| objects | 63 | 63 pass | 1 worker, 1000 MB | 537 s | 1.60 GB |
| vegetation | 67 | 67 pass | 1 worker per asset, 1000 MB, two halves 33 + 34 | 3195 s + 3249 s | 1.79 GB (one asset) |

(Sum: 14 + 39 + 39 + 77 + 58 + 9 + 16 + 8 + 63 + 67 = 390.)

The first vegetation run (4 workers, no memory model) also passed 67/67 but peaked at 3.9 GB, over the grant; it was redone serially. A later re-run of machinery with 4 workers peaked at 1.7 GB and was redone with the 1000 MB grant.

## Failing assets (first run) and their re-run
| Asset | Rule | Diagnostic | Cause and fix (lane fable-check-fixes) | Re-run |
|---|---|---|---|---|
| vacuum-cleaner (appliances) | support-switched | `structure.supports: nozzle-contact is permanent but switched off by a pose or clip contact span` | asset fixed | pass (6 s) |
| mobility-scooter-user (humans) | suitability-gap, suitability-feature (1:500) | `basket-rim-0-1+basket-wire-0-1: 0.066 mm < 0.15 mm`, `basket-rim-1-1+basket-wire-0-1: 0.095 mm < 0.15 mm`, `basket-wire-0-1+basket-post-1: 0.065 mm < 0.15 mm`, `basket-wire-0-1+basket-wire-1-1: 0.077 mm < 0.15 mm`, `basket-post-2+basket-wire-2-1: 0.065 mm < 0.15 mm`, feature `basket-wire-2-1: 0.135 mm < 0.2 mm` | asset fixed | pass (50 s) |
| used-insulated-copper-coils (components) | evaluation (poses, clips) | `Maximum call stack size exceeded` on pose reinstalled, reinstalled-off and every clip start-up instant | `Math.max` spread over 512k values in the structure solver overflowed worker stacks; fixed in code | pass (68 s, 4 workers wanted, 900 MB pool budget, peak RSS 3.6 GB, see perf report) |

No rule or tolerance was changed.
