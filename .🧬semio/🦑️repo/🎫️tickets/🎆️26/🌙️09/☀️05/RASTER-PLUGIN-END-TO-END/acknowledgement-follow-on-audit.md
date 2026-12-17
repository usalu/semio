# Acknowledgement Follow-On Audit

Read-only source audit, 2026-12-12. No build or browser run.

The terminal bridge acknowledgement is not the end of scene retirement. In `🧯️surface-state-and-retirement/🦀️.rs` lines 171–188, acknowledgement clears the external close token and target, then returns false. Later turns retire gesture, hover, transfer and other owners; `close_retired_scene_surface_one` clears the scene retirement slot only when the owner completes (lines 509–519).

The new direct WASM pump path in `🎞️frame-generation-and-os-host/🦀️.rs` lines 381–389 is gated by bridge occupied. It stops directly advancing the scene as soon as the exact acknowledgement clears that bridge. Browser output and frame demand likewise consider bridge occupancy and `ui_document_close_pending()`, but the latter checks only the retained document close queue (`🤝️contracts/📥️lifted/🧩️retained-ui-engine/🦀️.rs` lines 148–152), not the scene retirement slot. If that queue is empty and no unrelated work schedules frames, an independent scene retirement can remain unfinished after acknowledgement. This is a conditional source-level risk, not an observed subsequent stall.

An outstanding document close queue can supply the wake: `close_ui_document_one` advances the scene before its queue (`📕️close-scene-pointer-and-dispatch/🦀️.rs` lines 75–85); frame document consumption also advances it (`📄️retained-document-consumer/🦀️.rs` lines 223–235). Confirm whether this run has such an owner and whether output/frame scheduling continues until the scene slot empties. A scene-retirement-pending predicate included in the wake and direct pump would cover the independent case, subject to ownership and scheduling tests.
