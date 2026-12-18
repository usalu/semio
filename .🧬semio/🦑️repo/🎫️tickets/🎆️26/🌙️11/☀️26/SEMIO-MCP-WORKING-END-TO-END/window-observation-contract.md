# Exact Window Observation Contract

The actor publication package now has a language-neutral proposed readback schema and fixture. It binds a capture to space, document, plugin, app, actor instance and activation generation, concrete window and kind, document generation and window transient generation. The selection is the bounded original UTF-8 JSON bytes in base64, preserving `null` separately from a zero range and avoiding JavaScript number coercion. It is an observation contract, not an action receipt and not a new running endpoint.

The schema checks the closed envelope, identity presence, canonical u64 range, base64 syntax and a 5,464-character encoded payload limit. A future receiving owner must additionally check canonical base64 decoding, valid UTF-8 and JSON, decoded byte limits, the selection's declared domain schema, current authenticated owner and exact captured generations. Schema validation by itself conveys no authority, freshness, action causality or guarantee that bytes came from the guest. The current generic typed-page ACK does not deliver a bound window identity, so no browser adapter or synthetic receipt was added.

The managed Bun test validated the fixture and refusal cases with Ajv: one test, ten assertions. It round-tripped null and a range from the fixture as bytes; it did not exercise a live guest or mount.
