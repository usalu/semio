# WGPU Prepared Census Review

## Verified from source

`PreparedRenderJob::measure_next` first walks Draw and Overlay for the usage census. `advance_pipeline` then performs six independent walks: Validate, Snap, Order, Tessellate, Batch and Hash. Each visited unit contributes to the rolling digest. Tessellate additionally records the pre-advance cursor and overlay provenance in a command; the presentation encoder consumes those commands. Every pipeline unit is separately fueled, yielded and acknowledged by the original caller when the frame owner supplies one fuel. Eliminating or fusing passes without preserving those effects changes externally observable work and packet data.

The material-texture-key cursor recomputes the sum of at most five texture-key byte lengths for each key byte, in each walk. This is bounded duplicate work, but a per-job cached sum is not justified by the current public owner contract: `PreparedRenderJob.input` is publicly mutable between resumed units. A caller can alter the material after one unit, and the existing next unit observes the changed input. A cache without an immutable input contract or a paid mutation/version witness changes behavior. Moving a length into the public cursor would also change command cursor representation. Neither change was made.

The census also rereads the draw list's `motion_pending` boolean for every unit. Its cost and presence in the observed scene were not measured; removing those reads would not reduce one-fuel handoffs, so it is not evidence for the observed multi-second latency.

## Pending

No renderer change, performance measurement or neutral executable oracle was made in this review. A lawful next experiment needs either an immutable input contract and tests covering mutation, one-fuel cancellation, exact receipts, cursor/command order and packet digest, or guarded paid phase diagnostics linked to the packet revision and an actual presentation marker. The reported preparation spans are not proof that any of these repeated operations dominates camera latency. Native and browser parity and measured end-to-end effects remain unverified.

## Diagnostic API boundary

The existing renderer sink `semio_renderer_wgpu_host_base::log_debug_diagnostic(&str)` takes no original-caller grant, effect, progress or receipt. Its native branch writes with `eprintln!`; its browser branch constructs a `JsValue` string and sends it to the browser console. Neither branch offers a bounded allocation/work quote or receipt to the preparation or presentation caller. The existing preparation start/done traces therefore cannot be extended into the requested **paid** instrumentation by simply adding formatted messages. The retained diagnostic machinery found in the repository manages retained error objects and their retirement; this review found no grant-aware renderer console publication API.

`PreparedRenderJob` also exposes no preparation-phase snapshot, though the checked-out worker job could supply one if a bounded observation and publication contract is added. A correct presentation marker must distinguish the onscreen path's `frame.present()` from `accepted_offscreen` in `PreparedGpuPresentPhase::Present`; neither implies that changed pixels have reached the display. Packet `scene_revision` and `preview_generation`, together with the frame owner's generation, are available across the presenter admission and can link records if a paid sink and phase observation are provided. No such records or neutral test were added here, and actual pixel/input correlation still requires an external synchronized observation.
