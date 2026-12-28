# Stored mesh Puzzle handoff

## December 28 at 14:02 UTC

Block 3D and 5D catalog serializers now distinguish ordinary mesh URLs from local byte references. Standalone JSON refuses unresolved `semio-blob` URLs. The 5D summary port uses the same refusal, and the 3D catalog emits the canonical GLB media type on attached rows even when the authored source has no file extension. The two serializers accept a resolver for the selected snapshot, keep the exact authored ordinals, and emit the existing portable ZIP schema without including the source's local reference. Puzzle ZIP decoding rejects a foreign retained URL beside an otherwise valid mesh attachment.

The language-neutral [URL cases](🔣️stored-puzzle-catalog.json) cover canonical and malformed local references, case, authored archive aliases, and ordinary public URLs. The independent Python ZIP and JSON oracle validated the actual Block 3D and 5D serializer output, exact GLB payloads, CRC, ordinals and manifests. The real Puzzle 3D decoder restored the attachment and the real Rust ZIP encoder and reader ran. The snapshot models were shape-compatible stand-ins and the resolver returned test bytes. Full product crate and mounted consumer tests remain separate gates.

- The fixture ran red for the missing standalone URL policy in `20261228T135822367Z-47464-ltbqmp`, then green in `20261228T135912178Z-56910-jf9d27`.
- Compiling the actual producer paths found ambiguous argument inference in Block 5D's JSON object insertion in `20261228T140108646Z-80319-6n7x3w`. Passing the keys directly fixed the compile error, and both producer paths passed in `20261228T140121152Z-83003-mq837p`.
- The real Puzzle 3D reader reproduced acceptance of a local URL in `20261228T140154750Z-89712-f32too`. The updated shared reader refused it in `20261228T140218432Z-94478-7bhdtj`, while the existing ZIP cases and both producer paths also passed.
- The [native round trip](📓️native-model-input.md) now connects the real native staging writer, BlobFolder, byte tree and renderer stream over a 1,048,704-byte synthetic GLB container. Both early cancellation and cancellation after partial writes preserved prior published content. The viewport mailbox and yield are test stand-ins.

The byte-resolving catalog path still needs an operation-scoped host read tied to the captured current snapshot rather than the historical archive roster. The existing named export path reports an explicit refusal when it finds stored references and lacks that reader. The catalog limit remains 750,000 bytes for a single transferred GLB and 3 MiB for the ZIP. Transferring larger meshes needs a retained-byte consumer path in Puzzle as well as a verified producer. The 1.44 MB Block document archive test targets a different format and does not prove a Puzzle transfer.

The [CAD BRep work](📓️cad-block-exact-brep-interchange.md) now has a focused exact-child ownership/read test. The actual downloadable CAD action still needs a bounded native Pack writer and a placement decision.

The Block guest and corrected shell, Puzzle guest, and both receipt-pinned watchers still had live handles in `20261228T140234313Z-97376-xidqs3`. Block's command admission waited for 768 MB with 22 MB spare under the managed budget at the latest sample. The verified Pages checkout remains at receipt `bf9d8f8a937ff433015f7c27f033c3f49408ee0cff904810f94748e764601f56`.

The [retained-byte authority audit](📓️retained-byte-read-authority.md) confirms the existing native and WGPU web per-hash transports and identifies where to bind the new read to the exact snapshot and request lifecycle.
