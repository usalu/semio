# 3D Adaptive Browser Stall Audit

The Demo has two load cases and one combination. Each adaptive pass runs three complete numerical children, displayed source last; each child remeshes and solves, and only the last round records one pass. The session asks for UI refresh when a pass is recorded; `adaptive_history_view` returns None before the first finished pass. This schedule was already introduced in ws27 before the December 15 browser baseline and by itself does not explain the regression.

The displayed `Preparing analysis` is not a precise stage witness: `progress_stage` maps many intermediate stages, including solid mesh copy, solid-node/tetrahedron construction and loads, to `fem3d.preparation`; additionally the session requests a panel refresh only on a completed pass, so an earlier caption may stay visible while the numerical child advances. The 900s standalone timeout and 1,655,820ms matrix timeout establish a failure to observe history/stop, not which internal stage stalled. Three `noteShellCommand` wasm unreachable traps appeared after opening Tasks at the end; their correlation with the numerical job is unproven.

The existing native visual-job `adaptive::the_mounted_loop_watches_every_load_case_and_refines_on_the_envelope` drives bounded multi-round child scheduling and close against a small two-case slab; the existing ignored `⏱️settle` stage profiler records exact enum stages and turn counts for a House. Neither reproduces the Demo's three-source browser request. A useful next witness is a bounded Demo adaptive drive with source round, exact enum stage, progress and cancellation/close, compared with the same cold solver; it needs a coordinated native lane or diagnostic component. No source or build changes were made.

## Settings-first trace and React effect custody

In the uncapped settings-first trace, reactor poll 48997 returned `cancel-job` for 17568542146372304898 and `spawn-job` for isolated `semio.fem3d.mounted-live-visual` 17568542146372304899, with idle status and command-ingress kind 0. No subsequent `startJob`, `stepJob`, or `cancelJob` for the replacement appeared, although later framework jobs ran. Command page sequence 95 was staged afterward at trace 49035. The trace alone does not identify which host caller submitted the effect-bearing poll.

React `PluginRuntime/🚚️handle-turn-drive/🟦️.ts` routes a completed effect list through `routeHostEffects`, which starts isolated work by exact actor and job identity and serializes start on the actor ingress. The queued-command path retains effects until ingress and acknowledged settlement complete. `compactAcknowledgedTurns` preserves turns with effects; if settlement throws before routing, the accumulated host effects are discarded. The observed idle ingress does not establish that the specific effect pair came from an owned command.

React `PluginRuntime/🧩️module-loader/🟦️.ts` refresh similarly accumulates effects through `settlePluginTurn` and successive refresh handoffs before routing. `settlePluginTurn` can throw for a cancelled control signal after consuming guest turns; a later refresh failure also bypasses routing. This is a concrete custody hazard consistent with a rapid refresh cancellation losing the replacement spawn, but the trace does not show the host caller or prove cancellation. Correlate refresh control cancellation and route invocation before selecting a repair. Host effect custody must survive cancellation and errors, while preserving actor ordering and exactly-once cancellation and admission.

## Enable-first trace work

The numerical job's 1090 recorded steps used 897,184,136 work units across multiple phases: steps 0–99 transferred 121,533 items and 8.2 MB, 100–299 did 79.7 million work units without transfer, and later custody transfers separated further compute-only spans, including 612.6 million work units across steps 700–899. This shows changing phases and retained computation, not a single blocked transfer. PCG is one possible compute-only contributor, but its own batch cap is 1024 units per call and the trace cannot identify which numerical stage produced the large outer job steps. No stage or infinite loop is established by these totals.

## Effect handoff regression

A schema-validated language-neutral fixture covers an ordered cancel, replacement spawn, and presentation notification. The focused React settlement test checks that the first two effects are handed off exactly once before second-turn patch acceptance throws, and that successful settlement returns the notification. SQLite independently selects the non-admitted effects. Direct Bun execution passed: one test, six assertions, zero failures. The test process loaded while the implementation was being edited, so this run is not evidence of a pre-fix failure.

## Deferred debt compaction regression

The acknowledged-turn regression exercises an effect-bearing turn with three deferred events, a silent explicit zero, and an ordinary turn without a count. Its SQLite oracle chooses the most recent explicit value, while the test also checks the effect survives. The deferred-settlement fixture's fake continuations now report zero when their queued debt crosses, matching the actual actor contract. After the production repair, both focused files passed: three tests, zero failures. The attempted pre-fix invocation omitted the path prefix required by Bun for the nonstandard test filename and matched no files, so it was not a red run.

## Adaptive trap and WASM memory ceiling

The lean d33 trace ends in `stepJob` 1821 with a WebAssembly `unreachable`. The decoded call chain reaches the Rust `RawVecInner::with_capacity_in` allocation error path at `alloc/src/raw_vec/mod.rs:439`, consistent with failed allocation. The staged core's memory section has 418 initial pages and a maximum of 8192 pages (512 MiB); `.cargo/config.toml` explicitly links with `--max-memory=536870912`. The native plugin host also defaults to a 512 MiB maximum. The job's cumulative retained-capacity receipt is about 452 MiB, but this is not the same as actual live linear memory. The exact numerical allocation and its requested size are not yet established; the ceiling alone does not establish whether raising it resolves the adaptive workload.

## Ordered LDL allocation and retry ownership

The decoded d33 function matches ordered LDL's symbolic count prefix and subsequent index and floating-point factor allocation. Factor allocation now uses checked offsets and fallible reservations, constructs buffers before publishing them, and maps refusal to the existing storage faults for direct and block solves. It reuses the symbolic flag buffer. On direct storage refusal, the job can transfer its original matrix and right-hand side together exactly once, leaving the direct owner terminal; the mounted caller can use those originals for an iterative retry. A focused law covers exact transfer and a deterministic impossible-size request covers allocation refusal. Native execution is pending while the shared J native build lane is occupied.

## 512 MiB iterative fallback survivability

On direct storage failure, the temporary factor allocation buffers are dropped and `DirectSolve::fail` drops its retained direct working copies, ordering, permutation, factor, and work vectors. The original matrix and right-hand side move to PCG without cloning. The CSR assembly owner deliberately remains for reaction recovery, including its upper matrix in symmetric assembly. WASM linear memory does not shrink, though the guest allocator may reuse freed blocks.

Mounted PCG reuses the original right-hand side and allocates six additional paged f64 vectors, approximately 48 bytes per free equation plus page metadata and rounding. Each page is funded independently. It can still refuse construction with `pcg-construction-owner-allocation` or `pcg-construction-owner-page-capacity`; a finished iterative solve is rejected if unconverged or its residual exceeds the configured limit. Available traces establish neither peak live memory nor convergence at 68,187 elements under 512 MiB. The expanded-cap direct run's 563,216,384-byte high-water mark cannot establish the PCG peak. A small forced-storage test can verify the transition and exact owner transfer, but the representative 512 MiB browser replay must record stage/fault, free equations, PCG iterations and residual, memory high-water, and completed adaptive history to establish end-to-end behavior.

The `MOUNTED_GUEST_MEMORY_BYTES` constant currently says 2 GiB and claims to match the linker, while `.cargo/config.toml` says 512 MiB. Existing `a_full_default_mesh_fits_the_guest_linear_memory` explicitly asserts the two equal and separately checks full-extrusion sizing, so these declarations are inconsistent and changing only the constant does not establish that the specified mesh budget fits.

## 3D consumer reuse

The 3D session now clears its verified-source memo when a Model or Window consumer first claims a slot, matching the corresponding 2D ownership rule. A same-thread regression retires each consumer, claims the same slot for a new app using the same source/version, and checks its named request and binding. Native execution is pending the shared build lane.

## Native House debug duration

The exact `fem3d_production_numerical_child_solves_house` fixture currently expects 21,754 analysis nodes and drives up to 16 million numerical turns and four million close turns, then remeshes through the cold bridge for comparison. Historical `ws29-session-visual-slots.md` reports the two House session tests (about 50,000 tetrahedra) as taking hours in a debug build; `ws5-mounted-capacity.md` records this exact test exceeding 30 minutes before it was stopped. A later historical release measurement in `ws30-stock-attribution.md` reports 261.38 seconds for the exact House production-child test; the ws44 release session suite finished in 76.08 seconds, but its source may differ. These figures do not give a present debug ETA or establish the currently running stage. Continued CPU and memory growth are compatible with work but do not prove eventual completion.
