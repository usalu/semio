# Development Speed Roadmap

The highest-leverage change is to make the shortest trustworthy feedback loop the default. On XLSX, a focused source-handback test admitted 405 Cargo units and reached unrelated OS and UI code. The current browser run also depends on rebuilding a descriptor through graph setup and publication. Fleet readiness has rejected work before dispatch, and a partial replicated tool update temporarily broke even lightweight local commands. Each delay occurs before a product assertion can run.

## 1. Make verification follow product boundaries

Give each feature a small native integration target and a browser journey that consumes the published product. Put format fixtures and expected outcomes in a shared, schema-validated corpus. Generate or check format expectations with an independent library in the test harness. Keep user journeys such as XLSX open, edit, save and reopen against real product entry points. Measure the Cargo unit closure and peak memory of focused targets in CI. Move test-only registration and framework-wide fixtures behind explicit larger targets. Start with snapshot-read handback and Office, and preserve the wider gates for their integration boundaries.

## 2. Make exact-input reuse work across hosts

Give the graph, descriptor emitter and browser component separate incremental keys based on each producer's actual source closure, lockfile inputs, toolchain, platform and configuration. Store results and their provenance in a content-addressed shared cache, validate them at consumption and coalesce concurrent requests for the same key. Remove unrelated workspace inputs only once dependency tracking can show they are irrelevant. Count why reuse missed. Make identical inputs a cache-hit regression, and make a change in a real input a cache-invalidation regression.

## 3. Separate editing from activation of build infrastructure

Keep live editing in the replicated tree. Build the launcher and its protocol clients as an immutable, versioned generation. Validate CLI startup, a lightweight tool call, fleet readiness and the snapshot path before switching the managed entry point atomically. Retain the previous generation for recovery and bind every running job to its own tool and source identities. Use leased, immutable source lanes with independent garbage collection so capture never deletes a mounted lane. Emit a distinct result for a run that falls back to live inputs so it cannot be confused with exact-current verification.

## 4. Give fleet dispatch and local execution one observable contract

Read only the named worker for explicit placement. For automatic placement, gather the required observations under a bounded deadline. Version the discovery contract and return structured readiness, refusal and timeout reasons. Run an automatic local fallback under the same verification contract when remote admission is unavailable. Deduplicate equivalent jobs by input identity. Schedule against measured memory cost as well as cores, reserving room for lightweight checks and handling cancellation across processes. Treat productive throughput and wait time as the resource goals.

## 5. Make the supported workflow discoverable from repo

Define feature-level recipes that expose the minimum verification target, the full gate, their required outputs and their evidence. Make a development-server recipe report the verified URL and binding plus a health check, as a running process alone says little about client reachability. Surface a job's owner, phase, queue reason, last heartbeat, inputs, output and relevant log tail through the same status interface. Include the supported next command in actionable diagnostics so another agent can resume without reconstructing the run.

## Sequence and measurement

1. Baseline XLSX and snapshot-read on one host. Record time to first product assertion, phase durations, unit counts, peak memory, exact-input cache hits and reachable dev startup.
2. Reduce the focused test closures and add recipe-level status. Rerun the same checks from cold and warm caches.
3. Prove generation activation and lane lifetime with deterministic regressions for a partial update, a leased lane and fallback provenance.
4. Address the biggest measured remaining wait with incremental caching and fleet dispatch. Track p50 and p95 queue and execution independently, along with successful remote dispatches and worker fallback reasons.


## First implementation slice

Use XLSX and snapshot-read as the pilot. Register a focused owner check, a mounted smoke check, and a published acceptance check for each. Let a mounted browser run consume a verified descriptor and component from a prior invocation with the same input identities. This lets browser changes reuse native build products and lets native changes start with the narrow owner check. Preserve one actual XLSX journey through open, edit, undo, redo, save and reopen, with an independent reader verifying the saved workbook. Keep the Strict and Transitional acceptance results individually visible.

Give each run a durable ID. An agent joining the work should be able to attach to an equivalent run by target and input digest, see the first failing stage and its evidence, or replay just the failed stage against the recorded inputs. Make ownership and cooperative cancellation explicit. A source change while a run is in progress should produce an identifiable result for the captured source and a clear instruction for checking the new source.

Use p50 and p95 **time to the first relevant assertion** as the primary metric. Pair those figures with queue time, warm hit rate, memory-kill retries and dev-server reachability. Run controlled cold, unchanged warm, and one-input-change passes before setting latency budgets. Add two early regression gates. Repeating an unchanged run should produce no compile misses in the verified closure, and touching a transitive input should invalidate exactly the work that consumes it. Use concurrency where it shortens those measured intervals. Duplicating the same cold build consumes memory and can make every agent slower.

Source notes are in [Snapshot Read Test Dependency Closure](snapshot-read-test-dependency-closure.md), [Current XLSX Browser Descriptor Candidate](xlsx-current-descriptor-candidate.md), [Live Repo Launcher Recovery](repo-live-launcher-recovery.md), and [Fleet Native Readiness Preflight](fleet-native-readiness-preflight.md). This is a proposed sequence. A fresh native run is still needed to quantify the snapshot-read dependency pruning.

## Dependency cuts and measurable exit criteria

The descriptor emitter and guest contract now name more of their defining crates directly. The guest contract still reaches both broad facades through the plugin ABI, and its cold-page type lives in the framework kernel, which depends on kernel UI. Follow and measure the remaining production edges before counting the direct-import changes as build savings. Start with the ABI's actual type and codec imports. If the cold-page exchange type can be owned by a lower-level contract without bringing along kernel behavior, move its schema and wire tests together. Preserve type identity across all callers.

| Pilot change | Evidence needed before rollout |
| --- | --- |
| Focused XLSX and snapshot-read checks | Record the actual Cargo units, elapsed time to first assertion and peak memory on the same host and source cut. Show that the focused checks run fewer unrelated units while still exercising production entry points. |
| Coalesced exact-input runs | Two simultaneous identical requests produce one execution with two subscribers. Cancelling one subscriber preserves the other. The same key on a second eligible host reuses the result and verifies its receipt. |
| Snapshot and activation reliability | Inject a partial replica update and a concurrently leased snapshot. A running job keeps its source and launcher identities, and a fresh job starts on the last verified generation or reports a precise admission failure. |
| Fleet and dev startup | Simulate unavailable fleet discovery and verify local fallback under the same evidence contract. Verify the dev URL from the client's network context, then check health after one restart. |

Collect the first comparison from the existing managed command and the pilot recipe. Use the same source, toolchain, fixture and runner. Report queue, graph, compile, publication and assertion time separately. Fix the longest measured phase first and repeat the comparison before extending the pilot to other products.
