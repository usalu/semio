# Typed effect custody

The typed-operation continuation previously encoded an owned kernel effect into a dynamic wire value and the reactor decoded it again. A `LoadDocument` SPR can turn each byte into a 24-byte dynamic value and the pack bridge clones the resulting tree. The optimized c07 stack identified this path during a surface-visible turn.

`PluginExchangeOutput` now retains one original typed effect, including on refusal. Continuation and inline draining stop when it is present; the reactor routes it after earlier encoded invocation effects. Remaining effects stay runnable through the app outbox. The `RetireOwned` output owns the effect until routing or controlled refusal retirement. Wire-encoded invocation effects remain unchanged.

Two focused laws cover original pack/SPR allocation identity and continuation stopping, and the reactor route preserves order after an encoded effect while retaining the same byte allocations. Both registered tests were cancelled while waiting for compiler capacity (runtime-ops run 20261230T180456271Z-49445-yp2fv2 and reactor-turn run 20261230T180716698Z-59037-zcjseh, each exit 130). Neither compiled nor ran. Coordinator Cargo check session 77571 remains queued.

The reactor route law was cancelled while waiting to favor the first custody law. Run it afterward with `repo test-rust -- semio_plugin_reactor_turn::reconcile_drive_and_publication_receipts::original_effect_route_tests::original_document_follows_wire_effect_without_copying_its_bytes`.

## Failure-path review

The original effect used to be popped before fallible completion construction; a completion error dropped the locally held effect without controlled retirement. Completion and effect use separate outboxes, so the continuation now completes fallible completion construction before taking the effect. A neutral failure law checks that a refused completion never calls the effect take and preserves the original byte pointer. The successful host output still routes frames before effects.

A second failure edge occurred when the continuation scanned the next instance after collecting the effect: a scan error would drop the local output. An effect-bearing continuation now returns it with a conservative runnable scan first; the next turn performs the fallible scan and may report its fault. A law checks that an owned effect produces the handoff scan and that the scan clears after delivery. Both new laws await Rust verification.

## Cross-layer review

The shared Rust reactor path is used by Linux and macOS: normal typed continuation, command ingress including original media, and response/intent routing all feed `route_exchange_output`. The inline exchange retains and forwards the original field, and stops its pump when one is present. `plugin_resume_task` and response-action constructors still create only encoded invocation effects and initialize the original field to `None`. The reactor’s refused-publication owner holds the full `PluginExchangeOutput` under its derived `RetireOwned` implementation. The review found no other proven missing constructor or consumer in these paths; compilation and runtime behavior remain unverified.

## Compiler results

Repository Cargo check 20261230T183552875Z-72885-iho31x checked both the production `semio-plugin-runtime-ops` and `semio-plugin-reactor-turn` libraries and exited 0 after 9m 10s of compilation. The standalone format attempt had timed out before execution; the production type check includes the later custody corrections. The four focused laws are now queued together in session 77327, run 20261230T190414696Z-84248-96r3jh. Its shared `original_effect_` filter selects both test modules. A checked host library does not establish a newly compiled Wasm result or browser behavior.
