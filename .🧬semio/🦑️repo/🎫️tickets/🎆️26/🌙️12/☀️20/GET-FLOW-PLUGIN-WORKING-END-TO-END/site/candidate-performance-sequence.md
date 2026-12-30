# Flow candidate performance: existing checks and sequence

Source audit, 2026-12-29. See `canvas-candidate-receipt.md` for the subsequently added receipt-bound graph mode; it supersedes the older origin-only graph instructions below. No candidate browser or build was run. Paths below are relative to the ticket unless stated otherwise.

## Candidate-bound user journey

`flow-acceptance.ts:419–431,455–473,615–617,980–1022,1264–1294` already exercises the published application in English and German, including an actual first-visit primitive evaluation and a connected calculation edit. After the candidate is ready, run from the repository root:

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/flow-acceptance.ts --candidate=<published-folder> --browser-channel=chrome
```

This runs the complete promotion suite; candidate mode does not permit `--only` or `--locale`. It verifies the publication receipt and component descriptors, serves only receipt-listed files with their expected hashes, and checks that the receipt has not changed. Its unique generated acceptance directory contains `report.json` and, on success, `accepted-candidate.json`; both record the receipt hash. This is the correct source of candidate-bound performance observations, not a standalone benchmark that proves promotion.

| Observation | Actual coverage | Budget or limitation |
| --- | --- | --- |
| `navigationToGraphReadyMs` | Browser performance clock sampled after the graph becomes visible on each case opening. | Measured only; this is not first useful evaluated output. |
| `firstVisitInputToValueMs` | First-visit Enter keydown to observing evaluated scalar 17. | Measured only, can be null, includes polling and automation scheduling. Insertion and navigation precede the timer. |
| `inputToValueMs` | Case `b`, actual edit to the watched connected result 81. | Measured only, includes observation overhead. |
| `warmOpening` | A second opening in the same context in `warm-open`. | Measured only; this uses the demo URL whereas first visit removes the example parameter, so it is not the identical document comparison. |
| `transferBytes`, `sameOriginRequests`, `responseStartMs` | Browser resource timing for the local server. | Observations, not a WAN benchmark or a network budget; browser cache and resource timing semantics apply. |

Each case is run once per locale per full invocation in a fresh browser context; repeated invocations are needed for a distribution. Fresh context does not guarantee cold OS, disk or browser process caches. Neither the overall scenario time nor ordinary 30-second/90-second correctness waits are a responsiveness budget. The first-visit and case `b` assertions verify correct evaluated values; they do not enforce a latency threshold. The suite currently does not report one end-to-end navigation-to-first-evaluated-value number. `report.json` identifies the requested browser channel but not the complete machine, browser version, load, or network conditions.

For a shorter investigation, `flow-acceptance.ts <origin> --only=first-visit,b,warm-open --locale=en,de --browser-channel=chrome` uses the real UI, but origin mode does not itself bind its result to a candidate receipt, and cannot replace the complete gate. The origin is a positional argument, not `--origin`.

## Authored graph frame budget

`canvas-layout-check.ts:16–18,151–170,213–229,266–301` contains the separate actual-browser graph benchmark. It pastes a synthetic 2,000-node add-node chain into the demo, waits until the graph snapshot has at least 2,000 widgets, then measures 240 requestAnimationFrame intervals during synthetic pan/zoom wheel events at each of two zoom levels. It reports median, p95, maximum and paint count. The authored baseline is 1,000/60 ms; the check fails if p95 exceeds 120% of that (20 ms) or no paints are observed. This is a workload-specific harness threshold, not a general Flow latency SLA or a threshold enforced by the candidate acceptance gate. The renderer string comes from a separate WebGL2 canvas, so it is not definitive proof of the graph renderer backend. Paint instrumentation and synthetic events can affect the measurements.

For a separate diagnostic after the complete gate, start the ticket server in one terminal and the benchmark in another:

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/site/serve.ts <published-folder> 8799
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/canvas-layout-check.ts http://127.0.0.1:8799/ --only=frames
```

This CLI server is **not receipt-pinned**: the server only enforces per-file hashes when supplied the optional file map by a caller, as candidate acceptance does. Therefore this graph result cannot by itself prove which receipt bytes were served. It uses bundled Chromium rather than the acceptance command’s selected Chrome channel and hardcodes the Metal ANGLE argument; cross-platform execution and production-candidate instrumentation must be established by the actual run. Its `🗑️generated/layout-check/report.json` is overwritten on subsequent runs. `--self-test` tests the harness on a synthetic page, not Flow.

## Workload attribution and order

1. Once the candidate build and other resource-heavy work finish, run the full receipt-bound Chrome command once. Retain its generated directory, receipt hash, locale, browser version, machine/GPU and relevant background load. Treat its output correctness as the gate and its latency values as baseline observations.
2. Repeat the same complete candidate command sequentially at least twice with the same receipt and environment; compare like locale/case and report individual values, not an asserted percentile from three samples. Do not mix first-visit with warm demo opening. Any shorter positional-origin diagnostic is separately labelled unbound.
3. Run the existing 2,000-node frame check separately, preserving each overwritten report if repeating. Record its own browser and renderer conditions, its 20 ms p95 check, and the lack of candidate receipt binding. This is the available rendering stress check, not a cold-start or edit-result test.
4. For CPU/engine investigation only if the UI observations warrant it, `engine-scale-check.ts <loopback-origin>` performs four trials each for 200, 2,000 and 10,000 nodes with real WASM and independent SQLite result checking; `engine-pack-check.ts <engine-origin>` has a byte-pinned browser transport and optional `--profile`. Neither is a full UI or receipt-bound candidate measurement, nor asserts a latency threshold. The latter pins its fetched engine bytes but does not independently bind them to a candidate receipt. Historical loaded-host figures in `engine-pack-benchmark.md` predate the final candidate and should not be presented as its performance.
5. Keep baseline CPU contention, GPU/rendering contention, and network impairment as separate experiments. These checks do not inject controlled CPU/GPU/network contention or record attribution; local loopback resource transfer is not representative of a remote Pages connection. If no independently receipt-bound throttling route is available, label such follow-up observations unbound rather than modifying the promotion gate.

The candidate size validator in `site/pages-size.ts` checks authored publication host file/total size limits, including the receipt. Those are distribution limits, not response-time or transferred-byte budgets. See `site/cold-performance-observability.md` and `site/acceptance-performance-preflight.md` for earlier diagnostics; the later pinned transport in `engine-pack-benchmark.md` supersedes the earlier unpinned-engine caveat for that standalone microbenchmark only.
