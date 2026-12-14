# Layout progress and finish criteria

Status checked at 18:45 UTC on 2026-12-13. The goal and ticket are open.

## Implemented and checked

- The canonical signed Hub Browser journey now checks the actual picker fixture across SVG, PNG and PDF. SVG requires one visible image element embedding the exact picker bytes. PNG and PDF require both fixture colors at positions derived from that image's SVG transform. PDF.js checks the two-page output and rasterizes page one. This test assumes the fixture issue page occupies PDF page one and uses SVG geometry as its placement reference.
- Package evidence checks the open, original byte pages and close in one sequenced socket window. Older traffic with reused identifiers cannot satisfy a new Package export. Bounded failure stage labels and preserved primary errors improve diagnosis.
- Native and Browser WGPU ProgramBridge expose the missing binary host completion entry. Browser request IDs cross JavaScript as exact decimal and become WIT `bigint` before pickup. The response acknowledgment crosses WIT and the kernel with exact `u64` identity. Shell associates it with the currently held read, controller, instance and document binding. A successful reactor resolution needs funded space to publish its acknowledgment before the receiver wakes. The registry now classifies live requests from the actual Original read effects. Normal network, link and extension completions retain their existing effect budgets. A request removed from the registry loses its Original classification, so the Shell receives no acknowledgment for this remaining case.
- Prior fixes include paid source pages and bounded image decode admission, exact provider link/hash readiness, durable Drawing staging checks and cancellation, and compiler admission and memory-grant recovery. The earlier snapshot and tests are in LAYOUT-CONTINUATION-20261213T1832Z.md.

## Verification

- Twelve focused Node tests passed for exact response identity, SVG source appearance, raster color comparison, Package socket custody and diagnostic precedence. An independent Python `struct` oracle reproduced five fixed JSON identities including adjacent values over `2^53` and `u64::MAX`.
- The changed Rust files parsed with rustfmt. The existing exhaustive wire test has 57 fixtures for 57 current kernel effect variants, including restored upload variants. The Rust executable and native receive tests still need a working build. The signed Browser run still needs its renderer and dependencies. Measured end-to-end feature latency and cross-platform performance remain open.

## Remaining work and expected completion

1. Restrict acknowledgments to authenticated Original traffic and test late, stale and cancelled events across the mounted bridge. An expired registry entry and no acknowledgment remain distinct conditions. Confirm the bounded output does not delay an unrelated completion.
2. Connect the mounted export job to the Store-issued, operation-bound Original session, with bounded pull, exact source and paid close. The job qualifies links and currently passes no provider into its real export advance. PNG, PDF, SVG and Package need to use the assigned session. Confirm snapshot-derived PDF page placement.
3. Exercise Drawing's durable authenticated parent and genesis on the actual coordination path. Verify that pending or uncertain work cannot publish partial state.
4. Build and run the physical Native app and the fresh signed Hub Browser journey. Compare the same workflow and feature latency on macOS, Linux and Windows with warmed and cold builds. Build and runtime instrumentation must capture enough to distinguish transport, storage, decode, render and UI costs.

I can continue source work and low-cost evidence immediately. There is no defensible calendar completion estimate until the mounted export path and a runnable Native and Browser environment are available. The next verification checkpoint is a loaded component that can run the exact response and export cases with the signed fixture.

## Resource use and replica status

Three agents worked concurrently on reactor delivery, the canonical export verifier, and transport and fleet audits. Local checks ran in parallel where independent. The arm64 Mac had 10 available logical CPUs, a 1-minute load average of 8.69, 16 GiB physical memory, and 16,876,187,648 bytes available on disk at 18:43 UTC. The last Darwin dependency-image admission required 29,177,675,776 bytes. Repeated heavy retries or forcing cache reclamation would displace live compiler custody. Focused work continues using the registered native launcher.

At 18:36 UTC the local replica g1-m17 was still retired by the coordinator's stale-base guard. Daemon PID 6061 was running, shared-source verification time was unset, and persistent missing-blob findings remained. Fleet status showed zero registered runs and seven timed-out readers. The live build loader is missing an export from the shared platform storage module, and the stored launcher cannot load its Toml dependency from the absent image. Local checks do not prove fleet availability or replica convergence. A checked 36-file local recovery snapshot was created at 18:47 UTC without changing source. Snapshot SHA-256 is `7d0b3cfbdc35a81d79988dbe6b88dca50c1997308a418c8d39c8fff82c4b5cf1`. Preserve current local and peer source, retain scoped content custody, and follow coordinator-led recovery.

## Framework improvements that shorten future work

1. **Independent bootstrap and repair.** Ship a small dependency-image bootstrap and doctor as a pinned native artifact with no dependency on the store it repairs. Preflight space, distinguish incomplete source from missing backing, and perform atomic attach or resume. Measure time from a cold machine to the first successful checks.
2. **Fast schema and boundary lane.** Generate the WIT bindings, exhaustive mappings and exact identifier checks from one schema contract. Run cross-language fixtures for full-width IDs, paid response ordering and cancellable owners without compiling a renderer. Measure how often ABI and native decoder mismatches are caught before linking.
3. **Two integrated build lanes.** Maintain a lean, incremental developer configuration with scoped dependency closure and small parallel tests. Run signed asset journeys, full release linking and benchmarks in separate capacity-governed jobs that retain their dependency leases. Report queue time, warm hit rate and wall-clock first feedback.
4. **Trustworthy fleet handoff and source custody.** Gate scheduling on verified replica generation and readable source blobs, surface that state without expensive fan-out, and keep tested source digests and job progress under each ticket. Retain active cache leases and keep worker fallback routing independent of the rollout. Measure work displaced by repairs and tests stranded on retired workers.
