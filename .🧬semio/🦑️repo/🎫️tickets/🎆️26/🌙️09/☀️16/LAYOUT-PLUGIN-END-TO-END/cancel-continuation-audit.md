# Export Cancellation Continuation Audit

The observed PNG export Started operation 192 generation 1 and the exact cancel request reached the same actor. Its Invocation reply alone is not proof of an accepted lease cancellation: guest dispatch returns a normal empty result for an absent operation, an already requested cancellation, a missing lease, or a host effect already handed off. Actor, instance and generation mismatches produce a fault.

React admits the cancellation beside the current command-ingress holder via a wake and boundary queue. The holder awaits the cancellation thunk, including command-page completion and acknowledgement settlement, before continuing. A worker Invocation reply can precede release of that thunk; distinguish this by recording subsequent turn requests and ingress statuses.

The browser diagnostic observes AppChannel send-message frames, but typed-operation terminal faults can be separate typed-operation-result effects. The React typed-result router consumes those pages, parks a foreign fault for a live owning call, or reports it through the per-instance fault and settlement sinks. Raw worker effect token, generation, lane, and subsequent requests are needed to distinguish a missing guest fault from a transport or settlement issue. No runtime fix is justified until those observations isolate the actual boundary.
