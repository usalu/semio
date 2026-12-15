# Graph-plan admission starvation (2026-12-15)

## Symptom
`graph-plan` (wants 6231 MB, least 1726 MB, pid 62446 = graph service) waited 679 s on an idle host (6759 MB available) beside the service's own standing `interactive-service` grant (1536 MB, same pid); the run behind it starved (head-of-line).

## Root causes
1. Override rule too narrow: `hostAncestorOverrideV1` fired only when `ancestors>0` and no other grant ran. The standing grant of the request's own process is no ancestor, so it counted as foreign and the override never fired.
2. Override used the wrong need: the gate compared and booked `fixedMegabytes + minimumJobs*perJob` (= the wanted 6231 MB for a graph-plan, whose fixed memory is the wanted memory) instead of the least need (1726 MB), so even an eligible waiter could never fit.
3. Estimator (verified in `estimates.json`): not a runaway ratchet. Recorded slice peaks are real (4.0-6.5 GB per load, tree resident); ceiling samples (6553 MB, loads killed at the cap and learned at x1.25) are excluded while enough complete ones remain, the booking is the quantile of the newest samples capped by the newest three, times 1.15 (`measuredBookingBasisPoints`). 6231 MB is that quantile; the least (lean, 40%) is 1726 MB. The growth of requests over runs follows the real peaks; the liveness defect made it fatal.

## Fix
- `hostAncestorOverrideV1` (decision): facts `kin` (running grants of ancestors or of the own process) and `foreignRunning`; admit at the least need after `load.overrideAfterMilliseconds` when only kin runs, no soft stop, least need fits sampled available memory.
- Gate: kin = ancestors or `row.pid===pid`; need = `hostLeastMegabytesV1`; the ancestor deadlock check stays for ancestors only; override reserves the least.
- Tests (`🧪️tests/🪢️ancestors/🟦️.ts`): exact numbers (kin 2, 1726 MB least, 6759 MB available, 679 s -> admitted; 119 s -> not; foreign grant -> not; need above available -> not) and a gate test with an own-process grant.
