# R359 startup phase trace

`ifc-r359-startup-phase-trace.ts` is an experimental, ticket-only Chromium response overlay. It authenticates the retained `🗑️generated/r359-auth` package against manifest `8d58854687d745134bce67aac6680e7689d597c27bebbd0f34ed6b44e7de344e`, verifies its asset inventory before and after the browser, and asserts the exact SHA-256 of the 356,818-byte official curved beam. The physical site and ordinary source are not modified. The overlay checks that every replacement anchor occurs exactly once; a separate read-only inspection confirmed the original seven anchors on R359 in `20261231T165616637Z-52894-cdk54u`.

The probe marks UTF-8 intake, worker request, STEP parse, geometry creation, final post entry and return, completion receipt, main preview preparation and a canvas draw followed by an animation callback. A bounded 100 ms main heartbeat and long-task observer record interruptions. Worker and main marks use `performance.timeOrigin + performance.now()` to place them on a common browser time axis. The interval from post entry to receipt includes structured serialization, scheduling, delivery and receiver dispatch; it is not an isolated clone measurement. Post return estimates the worker-side synchronous post cost. Parse excludes the later graph validation and entity indexing; geometry begins after those operations. Canvas callbacks do not prove physical display presentation. Worker telemetry itself and response interception add overhead. Counts and event limits bound telemetry, although the selected fixture's operation itself remains governed by the application's existing limits.

The first managed request `20261231T165607420Z-44699-ipej2i` was cancelled after 123 seconds waiting behind earlier jobs, before admission; TypeScript parsing alone passed in `20261231T165646128Z-81966-xzr3yf`. Later run `20261231T170038936Z-3293-6r9rjn` reached Ready but exposed a missing post mark: this beam uses the worker's existing `ifc4x3-preview` fallback, not the batched `ifc4x3-complete` path. The probe now instruments both paths and waits briefly for the independent telemetry channel. The fallback sends the snapshot and geometry together; the prior boundary audit's focus on final geometry alone did not establish which path this fixture actually takes.

Corrected managed Chromium run `20261231T170124728Z-47242-vafkbn` passed both trials at 1280 × 900 with 30 entities and the fallback message in each. Durations in milliseconds are shown in execution order; trial 0 is cold and trial 1 follows a page reload. Neither is a statistically meaningful percentile.

| Interval | Trial 0 | Trial 1 |
| --- | ---: | ---: |
| UTF-8 intake | 1.4 | 0.4 |
| Worker STEP parse | 50.6 | 48.3 |
| Parse end to geometry start, including graph validation and indexing | 79.1 | 75.6 |
| Worker geometry | 674.0 | 671.8 |
| Worker synchronous fallback post call | 5.3 | 4.8 |
| Post entry to main completion receipt | 13.4 | 11.6 |
| Main worker return to preview prepared | 2.1 | 1.3 |
| Preview prepared to subsequent canvas animation callback | 33.1 | 32.3 |
| Automation upload start to that callback | 1,116.5 | 1,111.1 |

Heartbeat gaps during the two captured windows were at most 100.9 and 111.7 ms respectively; no long-task entries were reported in these windows. The heartbeat is a 100 ms timer and can miss shorter stalls. On this beam, measured worker geometry is the largest instrumented interval, and the worker's synchronous fallback post is much shorter in these two samples. This does not establish a general bottleneck or a performance regression: the overlay changes the served scripts, automation and host scheduling affect timings, there is no uninstrumented paired control or overhead measurement, and two trials cannot characterize tail latency. The completion interval includes cloning, scheduling and delivery; worker and main clocks are correlated using browser time origins rather than a measured handshake.

## Geometry subphase and paired fidelity

An additional two-trial run `20261231T170241160Z-19854-5good1` measured triangulation validation at 651.8 and 620.0 ms of total geometry intervals of 684.6 and 649.8 ms. Triangulation source capture was 24.7 and 23.7 ms; individual vertex, triangle, normal and index stages were each under 3 ms. These are elapsed intervals including cooperative scheduling, not CPU profiles.

The focused follow-up `20261231T170410873Z-1104-flh7xt` identified the direct writer path. For 8,112 triangles and 4,058 coordinate rows, validation invoked the index getter and transformed-point getter 24,336 times each, once per triangle corner. The preceding writer stages also iterate the source coordinates and triangles. Validation therefore revisits shared vertices and triangle rows; it does not read each source row only once. There were 14,750 continuation calls during validation, and the sum of timings around their awaits was approximately 54.0 and 48.5 ms out of 642.1 and 620.2 ms elapsed validation. The remainder includes computation, generator and telemetry overhead, and scheduling outside those awaits; it is not measured CPU self-time. Per-call timing itself perturbs this result, and timer resolution limits its precision.

The bounded baseline-versus-overlay run `20261231T170429493Z-17773-3s50ia` compared the same authenticated fixture and viewport. Both produced the same serialized worker completion SHA-256 `9331b6b7b1e05cca032b75ea4ae0b87f3df7c6f0537e6479c00d1a6812a262e0`, the same 876 × 540 canvas pixel SHA-256 `13b42e318de64d22be064444f03bf3cfe2f293f737abef793a4b663c3e8153cf`, 30 entities, `Ready · 0 diagnostics`, and the same 356,818-byte native download SHA-256 `aaf49fa0c33cb7d19d53b9d5f6e8a3f2d7c79356238eff3b973a10f2cfff0fd7`. This checks one fixture and viewpoint; it does not independently validate geometry or establish picking, cancellation, other inputs, or presentation fidelity.

Repeated point transforms were investigated as a cache candidate. In `🚪️io/geometry/mesh-writer.ts`, the array writer already privately owns transformed positions and charges the coordinate and index values against the original `remainingValues` grant. Its interface exposes writes, finish and close, not reads. In `🚪️io/geometry/triangulated.ts`, `writerSession<T>` accepts a generic caller-supplied writer; its validation currently rereads retained source rows through `point`, including numeric conversion and finite checks. The retained row arrays are not established as immutable across cooperative checkpoints for every caller. Reusing the owned output would require an explicit read and ownership contract for all writer implementations; allocating a separate typed point buffer would add temporary memory outside the existing logical output charge. Equivalence for mutable inputs, malformed inputs, cancellation and release of ownership is not established. The cache was therefore rejected at this boundary, and no optimization or performance estimate was made.

## Larger authentic fixture

The bounded follow-up selected the retained buildingSMART Certification-datasets Simple-Scene `Building-Landscaping.ifc` at upstream commit `80d976a9b193a26a8e928c3e79bff67af1de68a8`. The local corpus README records its original attribution and CC-BY-4.0 notice. Its `IFC4X3_ADD2` header, 1,073,991 bytes and SHA-256 `93253acebf6c2d9bfeb1300c3c8d2fdf663ea24746e5cddb8392aaf50f9a0ca8` match the retained corpus manifest. This is roughly three times the beam's byte size, though byte size alone is not model complexity. The same pinned `r359-auth` asset inventory was checked before and after each run; no physical Pages or ordinary source files were changed.

Instrumented Chromium run `20261231T170659612Z-46331-o1nu8l`, summarized by `20261231T170712018Z-56416-0su0cf`, produced the following two elapsed samples in milliseconds. As with the beam, trial 0 is cold, trial 1 follows a page reload, and the intervals are not independent CPU timings.

| Interval | Trial 0 | Trial 1 |
| --- | ---: | ---: |
| UTF-8 intake | 4.0 | 2.1 |
| Worker STEP parse | 122.6 | 122.2 |
| Parse end to geometry start | 201.0 | 209.3 |
| Worker geometry | 399.8 | 412.3 |
| Within geometry: summed triangulation source capture | 43.7 | 54.2 |
| Within geometry: summed triangulation validation | 6.1 | 5.6 |
| Within geometry: summed triangulation repair | 322.1 | 322.6 |
| Worker synchronous fallback post call | 18.9 | 20.4 |
| Post entry to main completion receipt | 40.7 | 41.3 |
| Main worker return to preview prepared | 5.6 | 2.7 |
| Preview prepared to subsequent canvas callback | 49.7 | 45.1 |
| Automation upload start to that callback | 1,140.2 | 1,147.2 |

Both trials used the same unbatched `ifc4x3-preview` fallback as the beam, with 141 entities. All seven instrumented triangulation writers used the non-direct path. Unlike the closed beam, the sampled validation stages ended quickly and the repair stages accounted for most geometry elapsed time. The larger payload had longer synchronous posting and post-to-receipt intervals in these samples. Heartbeat maxima were 121.8 and 103.2 ms, with no reported long-task entries; the timer can miss shorter stalls. These few instrumented samples do not establish comparative scaling, tail behavior, a general bottleneck or a performance regression.

Paired baseline and overlay run `20261231T170715463Z-58843-1vv8c7` matched the serialized worker result SHA-256 `744d744c9029ac0f0cb0392d5743773693bb335b80b594553b348a394a33b028`, 876 × 540 canvas pixels SHA-256 `77cd198bc9091789e555a11af12d7adf60997c0a9c7c4ed600e8df7060f3a4a1`, 141 entities, `Ready · 3 diagnostics`, and the exact native download hash and size above. The three diagnostics are present on both paths; matching them is not proof of complete geometry fidelity. This single fixture and viewpoint do not validate other inputs, picking, cancellation or display presentation. No optimization was claimed.

## Repair predicate and virtual guard

The non-direct path attempts repair only after validation throws `boolean-degenerate-triangle`, when no texture map or indexed color is attached. `repairExactSeamsSteps` further requires unknown closure, a nonempty mesh of at most 8,192 triangles and at most 16 degenerate faces whose three raw points remain distinct. It collects candidate points from those faces, looks for exact collinearity and interior edge placement with compatible normals, reconstructs bounded splits and requires complete topology validation before publishing. The optional source-owned exact proof has a 20,000-query limit, a bounded witness set and a second verification pass; failure leaves the original refusal path intact.

Counter run `20261231T171221794Z-13642-kk8cbo`, summarized by `20261231T171229216Z-19463-x3kvjf`, found 37,935, 46,563 and 24,717 candidate-edge tests across the three repairs, or 109,215 total. Across those repairs the cross predicate executed 112,805 times including the 3,590 initial face scans. Only 392 calls used its axis-collinear shortcut, 109 reached integer cross products, and none called the optional exact proof. The counts identify frequently repeated rejection work; they do not measure CPU self-time.

A guarded virtual-only candidate in `ifc-r359-startup-phase-trace.ts` computes one scalar rejection flag per edge. When exact proof is disabled, an edge varies on zero or multiple axes, and an endpoint has a non-safe-integer coordinate, the original cross predicate must return no witness for every candidate. The candidate skips that predicate while retaining the existing yield for every candidate. It adds no model-sized buffer; exact-proof and axis-aligned cases still use the original predicate. It remains an experiment, not an installed source plan.

Baseline versus candidate run `20261231T171700004Z-58061-9bbq1u` matched the complete worker payload, fixed-view canvas pixels, native download bytes and diagnostics for the authenticated landscaping source. Run `20261231T171707309Z-64090-03fgq2` did the same for a ticket-local in-memory mutation that duplicates one triangle index: both returned `Ready · 3 diagnostics`, worker hash `1c46294bb6fb897401bbc843b36079fb0e94d9c5423b306235d9a52b42c3d99f`, pixel hash `b511c2854b5bc11284add03405b443f17845d1b511e6e462397ec9e13ff17578`, and unchanged mutated native hash `6f75de009585790e38d6267e09fa69c71855e26535e055128ab9bcfb133b2fd0`. An earlier different mutation to a missing reference did not reach Ready within 30 seconds in `20261231T171410814Z-9557-g2xsin`; it does not establish a baseline/candidate refusal comparison.

In `20261231T171713745Z-70716-j8xvm6`, the probe programmatically clicked Cancel on the first repair-start telemetry event, before observing repair or worker completion, for both baseline and candidate. Export remained disabled and reopening the original source reached Ready. This tests that narrow cancellation scenario; it does not prove all cancellation races or exact-proof/malformed cases.

One ordered baseline-then-candidate pair `20261231T171724635Z-78777-c1isho` counted 103,190 skipped candidate cross calls while retaining their loop yields. Summed repair elapsed times were 315.4 and 294.7 ms and total geometry was 389.8 and 370.6 ms. An earlier expression variant measured 435.3 and 442.1 ms in `20261231T171615901Z-19522-3eyt4z`. The two nonrandomized pairs, different instrumentation and host variation do not establish a speedup or a safe general optimization. The virtual candidate was not installed.

Portable adversarial cases live in `ifc-repair-edge-cases.json`; the ticket-only `ifc-repair-edge-equivalence.ts` extracts the original cross predicate from the pinned R359 chunk and the actual candidate guard from the overlay. It compares decisions and simulated generator checkpoints, including cancellation after each checkpoint, and checks finite resolved cross-product decisions with the existing independent Three.js `Vector3.cross` implementation. Run `20261231T171924573Z-90366-kjb1x6` passed 11 cases and 54 assertions covering integer diagonal and reversed endpoints, fractional axis-aligned and non-axis edges, exact-proof-enabled mode, reversed endpoints, equal endpoints and nonfinite endpoints. This is a targeted predicate and checkpoint simulation, supplemented by the actual browser cancellation and full worker-result comparisons above; it is not an exhaustive proof of all topology, malformed finite admission or exact-proof outcomes. The candidate remains ticket-only because a repeatable gain has not been demonstrated.

## Counter-free ABBA check

Run `20261231T172548692Z-46451-enrwlx` used one Chromium browser and profile, the exact authenticated landscaping input and R359 assets, and baseline/candidate/candidate/baseline order. It removed per-edge, access and yield counters from both arms; both retained the same lightweight phase marks, heartbeat, worker-result capture, canvas observation and download checks. The first run was cold and later runs reused the browser profile. Summed repair elapsed times were **297.8, 286.3, 280.0 and 307.3 ms** respectively; total geometry times were 379.3, 358.1, 350.1 and 382.7 ms. The two candidate samples were lower in this one sequence, but two samples per arm, no separate warmup or idle-host controls, and retained instrumentation cannot establish repeatable gain. The earlier counter-instrumented pair also did not consistently favor the candidate. Keep it uninstalled pending broader controlled and correctness evidence.

Each of the four runs matched the same full worker payload, 876 × 540 pixel hash, native download hash and `Ready · 3 diagnostics` listed above. The existing independent predicate oracle was rerun in `20261231T172545073Z-43845-95uok2` and again passed 11 cases and 54 assertions. These checks cover one model and viewpoint and do not close the previously stated cancellation, exact-proof and malformed-input limits.
