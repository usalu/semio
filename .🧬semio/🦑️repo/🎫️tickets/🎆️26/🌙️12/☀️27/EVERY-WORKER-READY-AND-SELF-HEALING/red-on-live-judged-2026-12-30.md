# ⚖️ The four red files of the gate: fault or old test?

| File | Judgement | Reason |
|---|---|---|
| `⛓️hold-and-wait/🚪️gate` | **old test, no deadlock** | The gate finds the deadlock and asks the younger run to step back (seen in its own lines). The simulated machine then keeps reporting 12,000 MB although 1,536 MB were given back, so the other run can never be served. With the memory given back, everything the test expects holds. |
| `⚖️fair-admission` (1 test) | **old test** | Of 20 December. It wants the growth of a run that started after the waiting head to wait. The contract `⚖️head-growth` of 23 December, with a Python model and a Rust test, says the opposite on purpose, for older and newer runs alike. |
| `🌊️growth-starvation` (2 tests) | **old test** | As above. The danger it was written for (a command that waited 3,429 s behind growth) is what the newer rule accepts; whether that still happens is not measured. |
| `🎈️unadmitted-charge` (3 tests) | **a rule is missing on live** | It wants `memory.idle.adoptedAfterMilliseconds` = 30 s: a run that the warden booked without being asked counts at what it holds after 30 s, not after 10 minutes. Live has the test and the Python model, but neither the number nor the code; none of the 71 versions of the policy in the journals had it. m03's rescued work of 27 December has the number and the Rust side (`📏️decision/💳️charge/🦀️.rs`); its TypeScript side I have not found there. The third failing test is not looked into. |

The missing rule makes the gate book too much, never too little: safe, but it takes room away.

## Added at 17:50
- `🎈️unadmitted-charge`, third test: **a second lost piece.** When measuring fails, live's gate keeps the last figure; it should count the full booking until the next measurement (Rust does). Restored in `a-failed-measurement-counts-in-full-stage`. Measuring failed 0 of 150 times on the hub in one minute at load 75.
- `🛎️service-capacity` (3 tests): **old test.** A service that has just started holds its whole booking and plans at once; the newer `overlap.test.ts` says so. Corrected in `service-capacity-test-starts-the-service-stage`. A cancelled rebuild leaves the grant "serving" (`rebuildInPlace` drops the mark only after success), so nothing remains booked too high.
