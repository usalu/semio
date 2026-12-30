# Stored photo orientation

Preview preparation now walks the encoded image already in the document. The shared orientation parser reads a JPEG marker, PNG chunk header or TIFF directory entry at a time. Viewer preparation uses that same parser on retained pages, with a work quote for each of the at most twelve bytes in the next read. It allocates no metadata-sized buffer and loans no second original. A delivered preview still requires the image decoder to finish. The PNG decoder validates the eXIf chunk CRC during that decode.

Ordinary photo import can rotate and re-encode an original before storing it. Reading the stored bytes ensures an upright re-encoded image receives no second rotation. A bounded 4,096-read scan refuses an unfinished metadata walk instead of treating it as upright. Source progress reports the orientation stage and the composed job's cancellation law includes that stage.

Sharp and libvips verified the upright extent and pixels for tagged PNG, tagged JPEG and already normalized PNG. An independent CRC calculation confirmed the corrupt eXIf fixture. Libvips found the orientation in the fixture behind 4,096 valid ancillary chunks, proving it contains a late tag rather than absent metadata. The composed Rust witness checks the first three outputs and refusal for the two malformed or over-limit cases.

Seven changed Rust sources passed tree-sitter syntax checks. The targeted repo limits check reported two near-limit I/O rows and zero violations. The native compiler has yet to admit the current five-crate run, so Rust execution, retained receipts and the mounted cold Viewer result are still unverified. The Pages checkout holds candidate 39.

The retained Viewer worker now distinguishes an underfunded turn from a decoder allocation that cannot fit either remaining finite stock. The framework offers the worker a small metadata turn in the latter case, so it can settle the automatic preview as unavailable and retire its originals. Four neutral budget cases passed an independent Ajv and JavaScript check. The native receipt and cancellation witness remains unrun. Large originals can still exceed the available retained stock, and the current codecs retain a full raster.

The canonical assembly JSON transport suite passed two tests. A direct Bun run also preserved all twenty IEEE words and rejected a missing mesh. The typed assembly still needs document snapshot adoption and save/reopen, tracked in [the assembly transport report](./📓️49-assembly-json-transport.md).
