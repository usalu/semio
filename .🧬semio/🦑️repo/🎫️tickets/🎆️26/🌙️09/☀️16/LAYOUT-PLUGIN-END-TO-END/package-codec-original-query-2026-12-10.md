# Native Codec Original Query — 2026-12-10

ArtifactCodec carries an optional native original-query callback, compared as part of codec identity. DocumentCodecSpec carries the callback into the actual declared codec, and Layout uses the new app declaration method to attach its resolver. The callback takes a borrowed, already hydrated native snapshot and an exact link ID. It refuses the wrong snapshot type, invalid or ambiguous IDs and malformed BLAKE3 addresses; it returns absent, explicitly missing, or the 32-byte address from the snapshot. No caller-supplied address is used as evidence. Synchronous scanning is bounded to 4,096 links; larger snapshots are refused rather than scanned without a cooperative budget.

The neutral request/response schema and fixture describe this slice. An authored Rust regression invokes the query from the real Layout declaration, including absent, missing, malformed, duplicate and wrong-type cases. The independent Node SQLite fixture oracle passed. No Rust build or test ran here.

The callback is a native capability, not a Hub authorization or outward route. Hub replay currently returns serialized ArtifactPair, so an authenticated, frontier-bound hydration/loan into the typed query still must be wired and verified. Guest codecs do not expose this native capability.

Files: Store text I/O codec, codec factory and registry comparison; MCP guest codec constructor; plugin declaration spec and ready builder; Layout artifact declaration, test, neutral fixture and schema.
