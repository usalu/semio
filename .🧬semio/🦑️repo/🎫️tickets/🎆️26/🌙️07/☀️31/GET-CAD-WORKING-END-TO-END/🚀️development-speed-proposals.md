# 🚀 Development Speed Proposals (2026-11-29)

1. Checkout outside `~/Documents` (e.g. `~/semio`): macOS privacy gating of Documents stopped all reads from about 04:50 on 2026-11-29 while a permission dialog was open. Zero-touch setup should refuse or warn on gated locations and state the needed grant.
2. One host build broker for every agent: one queue, one shared target store, jobs sized by cores and memory. Seven to eight cargo runs at once on 10 cores made the hub wasm take 95 minutes and recompiled the same framework crates in several folders.
3. Immutable source snapshots per build: live edits by peers broke or invalidated builds (dwg-read, guest-contract, projection signature).
4. Working fleet offload for rustc units, so a 16 GB Mac does not compile about 850 crates alone.
5. Smaller plugin closure: thin cad component over a shared framework component instead of a 300 MB wasm (ticket SPLIT-PLUGIN-WASM-INTO-SHARED-FRAMEWORK-COMPONENT already exists).
6. Cached prebuilt tools (native transpile, preview2 shim, wasm-bindgen, session and cad_geometry bindings) provisioned by `repo tools setup`.
7. Native plugin boot harness to catch boot faults before a wasm build (ticket REPRODUCE-PLUGIN-RUNTIME-FAULTS-NATIVELY-IN-SECONDS already exists).
8. `repo` graph without a blocking memory gate for narrow runs: one `repo run` read the graph for 21 minutes; `repo cargo` was cancelled externally.
9. Runner routing owned by the project config, so vitest suites never run under bun, and an error instead of "Ran 0 tests".
10. Per-owner validation of committed descriptors at land time, so one stale descriptor never blocks catalog generation.

# 🚀 Second Round (2026-11-29, 23:00)

1. One enforced door for work: no build, type check, test or browser starts without `repo capacity run`; the safe compiler default (one thread, bounded jobs) is the authored default and only the admission raises it.
2. Compile the app once: a fixture crate (or a thin dynamic boundary) that instantiates the generic app behind non-generic functions, so a test program or plugin component does not monomorphise it again (7.5 GB per test program today, target under 1 GB).
3. Split the framework guest into a shared component and thin plugin components (300 MB hub wasm today, a ticket exists).
4. A plugin test that needs no browser and no link: run the real component in the native host with the same event loop (a ticket exists), so a product fault is found in seconds. Most of today's product faults (Duplicate panic, refused edits, reload) were found only through browser or app-level tests.
5. Graph service in bounded memory: packed rows, streaming per owner, results keyed by content; 4 to 5 GB and more than 16 minutes for a cold load today.
6. A measured memory budget per crate and test program that fails the build at land time, on the bound thread count, so the next 7 GB program is refused when it is written.
7. Build queue with fairness and priority, two lanes by declared memory, ended runs requeued; one shared target store, so agents do not rebuild the same crates.
8. Frozen source per build, because live edits by peers broke or invalidated several of today's builds.
9. Journey kit that reads stable ids and totals (aria-setsize, data-command-item-id), never rendered rows or names; most red browser steps of the day were test errors.
10. One coordinator rule for agents: verify by running before claiming, read the memory the kernel charges, never percent free; stop on the first pressure alarm.

## Member History verification boundary (2026-12-02)

The Flow two-replica law lives in `semio-s-artifact-flow-flow-unit-tests-2`; its manifest directly depends on the Flow runtime, infinite presentation, UI/plugin framework and the unit-test fixture crate. The law constructs two real Flow apps, authors a drag and History alternative, ticks the peer and compares journal transitions and each viewed head. Filtering its name does not remove that compile/link closure.

A concrete smaller first gate already exists in `semio-os-store-backbone`, `original-outbox/🧪️.rs::original_local_queue_donation_preserves_pages_and_all_denied_axes`. Its neutral fixture checks Memory and Channel queues, exact member lane, original paged backing, every denied grant axis, wake and paid disposal. Its manifest owns backbone/SPR/value dependencies without the Flow editor or infinite/UI closure. A complementary narrow test in the time-travel turns owner could use a minimal member/store fixture to drive the actual finalize producer through the same donor and force small grants, retries and cancellation. This second boundary requires a real producer-to-queue witness; the existing donor test alone cannot prove it. Keep the current Flow two-replica law for actual drag, peer fold, Commit/Branch/Supersede, journal and independent viewed heads, and separate Hub tests for network authorization, persistence and reconnect. No compile time or savings were measured in this source-only review.
