# Rel5 to out3 code-section witness

The rel5 Cargo receipt names the raw component at `/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/u/l/p17ed1/t-ce555540/wasm32-wasip2/debug/semio_hub_stdio_pdf_1_7_editor_prototype_component.wasm` (currently present, 218,577,886 bytes). The served candidate is `🗑️generated/out3/🔌️plugin-modules/📘️stdio-pdf/semio_hub_stdio_pdf_1_7_editor_prototype_component.core.wasm.gz.bin` (30,395,259 compressed bytes).

`component-code-proof.py` parses the component section framing, then streams each embedded core and the gzip-decoded served core in 256 KiB chunks. It matches first embedded core (index 0), and no other embedded core, on each of the following section payload length and SHA-256 pairs:

| Section | Bytes | SHA-256 |
| --- | ---: | --- |
| Import (2) | 5,315 | `695ee20ce7b26b2ac7964021f438f4bc7ee4e643c9067775369b17b3e58ebd9a` |
| Function (3) | 532,317 | `55032e685fcfe622f89cec39c0b265b395b0c50d3a9fdeb04fe98b19defd735f` |
| Code (10) | 199,648,468 | `fb62822ea96a8b21669b1617aff282ab94755a5142e0abee00bc997f00f76e7c` |

Observed Python process maximum RSS was 12,763,136 bytes on macOS; neither large binary was copied or fully buffered. Exact matching Import and Function payloads fixes the function-index basis, and matching Code payload fixes all defined bodies and their Code-relative offsets for these files. It supports a linker-map join only if that map belongs to this exact linked build and its offsets are calibrated to the same section convention. This does not produce source symbols, prove every other section identical, prove a currently running browser fetched these files, or establish that a later build has the same code. The receipt gives the local artifact path; the current bytes at that path were compared, not independently authenticated against an immutable receipt digest. This is a streaming SHA-256 witness, not a byte-by-byte independently implemented parser or a linker-map join.

## Ticket map join

`component-map-join.py COMPONENT SERVED_GZIP MAP BINDING_JSON INDEX...` verifies the component and map digests against a binding, compares Import, Function and Code bytes with the served core, subtracts function imports, and requires exact linker-map body offset and size. It returns all same-extent aliases, while rejecting imported/out-of-range functions, digest or served-section mismatch, and missing exact map rows. The binding contains `componentSha256`, `mapSha256`, and `coreOrdinal`; it must come from trusted same-link provenance. Creating a binding after the fact cannot establish that an arbitrary map belongs to an artifact. `component-map-join-test.py` independently constructs a tiny imported-function/alias case and checks refusal paths, and also checks the pinned probe against the earlier verified fixture; both pass. No large real map exists for rel5, so no rel5 source attribution has been asserted.

## Capture-derived binding

`capture-map-bind.py CAPTURE_JSON UNIQUE_TICKET_MAP OUTPUT_JSON` checks capture-to-receipt SHA-256, successful identical commands, exact map flag on the target compiler unit, a non-fresh target artifact, and receipt-indexed Wasm digest before writing an exclusive binding file. It requires a stable nonempty map under the ticket generated folder with a timestamp near artifact observation. `capture-map-bind-test.py` passes synthetic success, altered receipt, altered component, absent target flag and mismatched command cases. This has not been run on rel6. The receipt authenticates the component via the capture chain but does not contain a map digest: unique-path discipline and timestamps are supporting evidence, not proof against concurrent map replacement. An independently recorded same-link map digest would strengthen that boundary.
