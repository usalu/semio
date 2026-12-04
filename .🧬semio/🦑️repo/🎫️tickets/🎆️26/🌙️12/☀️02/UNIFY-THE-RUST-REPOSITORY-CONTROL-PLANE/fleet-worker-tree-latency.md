# Fleet Worker Tree Latency

## Bottleneck

Native rates completed in the three baseline full-detail runs. The worker source reached its five-second deadline in all three. Every full report retained 16 readiness rows, and no worker tree details arrived. An isolated worker read took 3.878 seconds; a separate run under contention took 5.989 seconds. The tree comparison alone took 1.238 seconds in the first measurement and 1.776 seconds in the contended one.

The worker tree path had collected all attestations three times and all retirements twice. It also read every published worker view for a query requesting one worker. The new path uses one set of validated attestation and retirement records for the view comparison and the existing checkpoint and journal verdict. Four reads can be in flight in each parallel phase. A scoped request opens the reference and selected worker view files. The fleet-wide evidence still determines the verdict, and previously published readiness and metadata remain available on cancellation.

## Live public queries

Three sequential measurements per command on the real macOS checkout produced these medians.

| Public command | Before | After |
| --- | ---: | ---: |
| Full JSON detail | 5.136 s | 5.103 s |
| Windows worker origin and workers section | 5.071 s | 3.120 s |

The workers source completed all three updated full runs with a 4.591-second median. Each full response contained 14 tree details. The origin response contained its tree on one of three baseline runs and all three updated runs. Backlog still reached its deadline in two updated full runs, holding the full-query median close to five seconds. The updated isolated tree comparison took 0.630 seconds and the full worker source took 2.441 seconds. [Measurement harness](trace-fleet-human.mjs)

## Verification

The neutral fixture compares the new output with the original TypeScript view and fleet report readers. It validates the exact selected count and verdict against the fleet schema, keeps matching and torn views distinct, and checks that an unreadable unrelated view does not affect a scoped query. Existing cancellation coverage checks that previously published facts survive an unfinished tree comparison. The fleet suite passed 44 tests and 6,171 assertions. Four attestation regressions passed, including three live fixture replicas publishing equal and differing views. Measurements and validation ran on the macOS host.
