# OBJ texture encoding link

The React release linker could not resolve `🔄️conversion/🖼️texture-encoding.ts`, imported by the live OBJ material resolver. Its existing focused test failed at module resolution in run `20270101T055351504Z-19492-wfw1nc`.

The missing module now exports the extracted encoding detector using the same PNG signature and JPEG signature and minimum length as the previous `obj-materials.ts` in HEAD. The live resolver continues to check that the detected type matches the selected file extension; its concurrent changes remain intact. Added coverage rejects truncated signatures and extension mismatches.

Focused Vitest run `20270101T055427122Z-72071-f92jrs` passed all eight OBJ resolver tests. The canonical release link was not rerun here.

## Shared prefix bound

The glTF conversion module now imports `TEXTURE_SIGNATURE_BYTES` to bound inline and ranged core texture reads. That export was absent from the previously restored module. The detector accepts PNG using eight signature bytes and JPEG using a three-byte marker plus a four-byte minimum; the shared bound is derived from the eight-byte PNG signature. The validator applies this path to core PNG/JPEG and skips extension image media.

Focused prefix and OBJ suite: red `20270101T061435580Z-75359-w49v5f`, green `20270101T061450832Z-91394-tg9gwj` (9 tests). The existing ranged GLB suite passed 18 cases including valid, mismatched and truncated embedded PNG and validator checks in `20270101T061511043Z-11465-zf8m4i`. No canonical link was run here.
