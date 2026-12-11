# WGPU Worker Frame Churn Audit

## Evidence and limits

The exact mounted large-sheet report records worker frame sequence 5,859,568 at 141.943 s, requestFrame true, nextDeadlineDelayMs 0, and roughly 150 additional ticks per 2.5 ms at one generation. The run did not commit the requested width: it remained 400. A separate correlated observation reports repeated inspection-panel generation 4, 109-node ingress refusals with InterruptedClose around 136.9 s, and roughly 214,000 sequence advances over the final 3.6 s. The raw Value 8192 input at 102.774 s and generation 69 prepare taking 28.564 s precede the typed operation; these observations do not establish that churn caused either slow preparation or the failed commit. The specific active pending predicate and close owner remain unmeasured.

## Worker scheduling boundary

- frame-worker/🎞️frame-and-introspection/🟦️.ts:11-21,41-49 increments its worker-owned sequence on every eligible frame turn, invokes the original native tick and returns continueFrame. Undefined original output also returns true. The counter is a turn count, not proof of distinct presented frames or UI-originated input.
- 🧵️frame-turn-scheduler/🟦️.ts:6-28,90-113 intentionally schedules an unthrottled MessageChannel task and rearms whenever frameStep returns true. This explains how the same input generation can advance rapidly without new browser rAFs.
- 🌐️browser-worker/🦀️.rs:582 makes continue_frame and request_frame equal to pending icon SVG preview OR, unless the presenter awaits runtime, any pending text, World3d, raster selection, settle, deferred frame, apply, live frame-build session, or pending presentation. It separately calculates next_deadline_delay_ms from scheduler deadline and current clock, clamped to zero. A true request plus zero delay alone identifies neither the active predicate nor an expired deadline owner.
- 🚚️browser-frame-transport/🟦️.ts:249-275,689-720 coalesces UI requests into rAF and uses one in-flight bounded input batch; a received requestFrame triggers another rAF, whereas the deadline timer is replaced only when no frame is requested. This feedback is distinct from the worker's own immediate continuation. Do not equate every worker sequence increment with an input transfer.
- 🧊️renderer/📮️mailbox-impl/⏳️pending-work-deadlines-and-spawns/🦀️.rs:35-47,50-69,89-103 documents why applies, text, World3d and settle must continue independently; deferred work conservatively reports pending if runtime cannot be locked. Instrument individual predicates, actual progress and presenter gate before changing scheduling. Retained frame ownership, prompt input/cancellation, finite step budgets, and independent wake/deadline delivery must remain intact. Pacing a blocked owner is safe only once its readiness/wake authority is established; a blanket rAF throttle, dropping continuation, or ignoring a zero deadline risks stranding valid work.

Paths above are under 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu.

## Document close boundary

The engine's 🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📄️retained-document-consumer/🦀️.rs:239-275 checks pending close, sets own_work for ingress, and explicitly treats InterruptedClose as retryable while preserving the ingress phase. 🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/📄️viewport-and-document-ingress/🦀️.rs:135-189 returns InterruptedClose when a candidate baseline, retiring document, or older ingress must be closed; it also returns the same result once after a close completes and its slot is cleared. This is a cooperative close boundary, not by itself a terminal failure. Repeated identical logs do not reveal which owner remains, whether its close makes progress, or whether owners are repeatedly recreated. Instrument owner kind, identity, close progress and slot transitions, then verify eventual admission and terminal close; preserve bounded, cancellable reclamation and generation authority. Correlation with the worker sequence and width failure is not proof of causation.

No source changes or builds were made in this audit.
