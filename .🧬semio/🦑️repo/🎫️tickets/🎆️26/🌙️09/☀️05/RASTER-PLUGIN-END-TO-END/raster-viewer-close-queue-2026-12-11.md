# Raster Viewer Close Queue

The observed `document=ingress` in `phase=CloseDocument` is the frame child document cursor's default diagnostic value (`🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs:129–140`). The CloseDocument phase does not drive that child; it calls global `close_ui_document_one` and waits on `ui_document_close_pending` (lines 233–239). It therefore does not prove document ingress is the stalled owner.

The global close wrapper (`🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/📕️close-scene-pointer-and-dispatch/🦀️.rs:50–121`) can stay pending due to retirement yield, scene surface retirement, a latched layout refusal, clipboard or intent custody, scene admission, or `Ui::close_surface_one` Pending; its final return reports an attempted close even when the surface returned Pending. The captured log has no `ui-doc retained close refusal` line. The UI engine's `close_surface_one` begins with `cx.should_yield()` (`🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🏁️ui-state-and-presented-input/🦀️.rs:318`), whereas the outer close uses `retirement_should_yield()`. They differ only for an active original-retirement loan whose deadline expired; current evidence does not establish that this frame is under such a loan.

A conclusive diagnostic must name the actual queue front token/generation and branch, including fuel, remaining deadline, retirement-loan state and the engine's surface-close phase/demand, with bounded sampling. Avoid treating the default child phase or attempted-progress boolean as proof. No source was changed or test run: an evidenced branch-specific fix cannot yet be selected.

## Exact-owner refusal gate

The gate now blocks only a mounted exact token/generation with a non-retryable layout refusal and no pending owned failure. `Layout.Admission` and `Layout.CloseAdmission` reach the engine's existing retry path; a stale queued token is not parked by the new generation's refusal. Permanent refusal handling is preserved. Six neutral cases cover exact/stale, absent, retryable, permanent and pending-failure states; the Rust law reads those cases and an independent SQLite oracle passed them in lightweight Bun run `20261211T024452366Z-8265-wxclal`. The Rust law and Browser behavior remain unverified until managed compile and rerun. No actual queue-front telemetry was added: the existing chrome child diagnostic does not expose that owner, and wiring a reliable phase/demand census across these crates is a separate change.

The existing sampled CloseDocument parked report now appends a read-only census of the actual global queue front: queue length, window, generation, exact mounted token/generation match, refusal stage, pending failure, gate result and scene retirement slot availability. It does not expose the engine's internal surface-close subphase. This diagnostic and the gate await managed Rust compilation and Browser verification; no build was started by this change.

## Early close sampling

Pending CloseDocument opportunities now sample at powers of two, recording the exact queue head and mounted generation, true surface close phase, scene ownership flags, refusal gate, retirement yield, fuel and retained grant currencies. The sample uses the existing chrome ledger and diagnostic log without advancing retirement. The UI engine exposes a read-only exact-token census. Sampling happens after the frame-level `cx.should_yield()` early return, so repeated frame-level yields are not independently counted; the emitted retirement-yield value distinguishes retirement-specific gating once the frame receives an opportunity. No build was run.

## Browser wake condition

The browser output continuation now includes the pending component surface close independently of awaiting the runtime. Its companion source/wire regression checks this position and `request_frame` wiring against six neutral scenarios. Independent SQLite/Bun oracle run `20261211T032159094Z-77820-neoiq9` passed all six; the native Rust test has not been built. This establishes the wake omission and repair at the source boundary, not that it caused the observed Viewer stall; actual Browser verification remains pending. The diagnostic renderer build began source preparation before this source edit, so its captured source must be attested before relying on it.

## Nested retirement diagnostics

The sampled close census now includes the sole scene retirement host, raster-started and owner/terminal status, registry and already-taken raster checkout status, and external target, engine token, close token and terminal state. The browser's opt-in runtime diagnostics report the component close host state on power-of-two epochs, including frame session, pending presentation and runtime wait, with the original output's pending state. These are observational only. A source capture must postdate the final raster-owned checkout field at 03:41:53 UTC; no compiler or browser test was run for these diagnostics. Epoch sampling can miss a pending interval that spans no power of two.

## Expanded close wake regression

The source/wire regression now checks both UI and component close in the browser continuation and winit frame demand, and checks that existing-output input-turn work includes both close queues while the presenter still receives only actual pending input. The neutral fixture includes UI-close and existing-output cases. Independent SQLite/Bun oracle run `20261211T034353154Z-8659-j25toi` passed all nine cases. Native Rust and actual Browser validation remain pending; this test asserts the wire and the independent boolean law, rather than executing the browser runtime.

## Exact browser reproduction at 03:36 UTC

The renderer from held cut `7c09d529be24872b139026ca0cfc64bd29a01bc0edb747cbf399e557728bc71e` passed compiler preflight in `20261211T033512382Z-97696-cxa16r`. Its Wasm SHA-256 is `c24f3e9a6cc550df4142ecfbd92b17fd2d313a942c8dd5a93abd20dd08c679db`. Mixed acceptance used that exact renderer and the verified Raster guest from cut `45ee4df2e9a7` in `20261211T033534720Z-98210-qw671t`.

Both role switch paths reached session publication and refresh. The retained close samples advance from Router to PresentedRouter on the mounted Raster composite. The last sample reports opportunity 64, document phase, two queued windows, and an occupied scene retirement slot. It shows available retained credits with no layout refusal and no scene authority or resource on the window. The unedited Viewer witness timed out at the old Editor display. The owned macOS renderer sample showed active compiled code on a dedicated worker and lacked JIT symbol names.

A separate CDP profile in `20261211T034522167Z-10795-vi2p2n` captured 11,854 samples over 21.19 seconds. The final two seconds included 213 samples with `OriginalBrowserOutput::advance` in ancestry, 23 through `redraw_offscreen_worker`, seven through `advance_component_surface_close`, and one through `retire_for_component_surface_close`. It confirms work inside the browser output path and occasional entry into the host close pump.

The next held build includes nested scene and host census details, plus both close queues in browser frame demand, continuation, and admission to input turns during a pending output. The presenter still receives the actual event and apply-pending signal. The independent nine-vector SQLite run passed at `20261211T034353154Z-8659-j25toi`.

A terminal external component close no longer satisfies `component_surface_close_pending()`. Its scene retirement owner still retains the token until it observes terminal state, acknowledges it, and clears the scene slot. The document queue remains the scheduling signal across that handoff. The next cut carries the document signal through browser demand and continuation while preserving the original presenter publication barrier. The profile's hottest Browser output subtree is canonical output source retirement, including the snapshot loan, as detailed in [the worker profile](wgpu-viewer-worker-profile-2026-12-11.md).

## Snapshot-loan close gate review

The proposed gate after `present_snapshot` and before acquiring a new snapshot loan preserves the preceding funded input pump, presenter and snapshot publication work. The frame worker treats an undefined original tick as continuation. Pending component-close occupancy includes active and terminal-but-not-yet-acknowledged bridge states. The `present_fault` exception keeps that host fault eligible for publication, but `runtime.take_text_fault()` and `take_frame_fault()` are called only after a successful redraw output, so those runtime faults may remain delayed while occupancy persists. Browser progress and fault behavior remain to be verified.

A source-order/wire regression and a neutral four-case boolean fixture have been prepared; independent SQLite oracle run `20261211T041224941Z-61689-75yoqn` passed. The source assertion is intentionally expected to fail until the production gate is added; no native test or Browser was run here.

The planned non-consuming `has_browser_frame_fault` guard covers both runtime fault sources before snapshot suppression. The expanded five-case neutral fixture includes pending runtime fault, and independent SQLite oracle run `20261211T041259032Z-62690-hizyt7` passed. Source assertions await the production getter and gate; actual browser progress remains unverified.

## Live close versus shutdown

The `e3890794c714` baseline in `20261211T040754471Z-53071-ow9ja9` reached the composite's Document phase at opportunity 64. Its scene owner `scene.1.1` had started Raster retirement with no raster owner, registry checkout or owned checkout. An external engine target and its close token were present, with terminal state false. The visible Editor frame remained through the test deadline.

The isolated Editor-to-Viewer test `20261211T041047453Z-59351-x9g3qf` triggered pagehide after capturing that same pending token state. Shutdown passed native close phases 1 through 7 and emitted `closed` for the worker. This establishes that the ownership can retire through shutdown. [Viewer-stall pagehide evidence](wgpu-viewer-stall-pagehide-2026-12-11.md).

Normal browser redraw now runs the existing bounded host and presenter work before deferring a new snapshot output loan for an occupied component close. An available presenter, text, or frame fault still takes the existing output path. Undefined Worker output keeps the transport polling. The five-case independent SQLite oracle passed in `20261211T041259032Z-62690-hizyt7`. The next direct renderer is building the gate and first-turn component-close sampling.
