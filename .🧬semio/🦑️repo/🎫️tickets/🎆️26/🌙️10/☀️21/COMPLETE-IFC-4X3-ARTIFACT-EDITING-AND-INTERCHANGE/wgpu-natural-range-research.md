# WGPU natural range bridge research

The bridge imports the missing natural-action-range module and passes request.range, an owner cancellation predicate, and a sender accepting a natural source file and abort signal. The call site does not define the range shape, ownership, read or release operations, or its producer.

A search of the OS TypeScript and Rust sources for sendNaturalSourceAction, WgpuNaturalActionRequestV1, natural_source_action, and picked_natural found no native producer or wire representation for this request. The renderer test configuration names a test for the missing module, but that module and its tests do not exist. Implementing a range adapter now would invent an unsupported protocol.

The remaining dependency is an actual native acquisition producer and its exact range interface, including lifetime, bounded reads, and cancellation behavior. Once present, a language-neutral regression with independent validation can be written against that contract before implementing the adapter.
