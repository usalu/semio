# R146 single-read earlier-edition import

The IFC4 and IFC2X3 worker now takes one source Blob. It streams that Blob for fatal UTF-8 validation and keeps those same bytes for IFC export. The extra whole-file text decode is removed. Resumed edit sessions use the same path.

The portable worker checks observed a second full text read on valid IFC4 and IFC2X3 in R145 (`20261228T173502857Z-1588-t2rjru`). R146 confirmed one stream and zero text reads per fixture, bounded chunking, reader release and late malformed UTF-8 refusal (`20261228T173817343Z-6418-6n708c`). Direct Description and Object type worker suites passed against the new protocol (`20261228T173629110Z-3704-t6xwdy`, `20261228T173629108Z-3703-g4cdnm`).

In the authenticated browser build, imports with a UTF-8 BOM, CRLF and inline comments retained every original byte in both editions. Name edits changed only their intended STEP slots. Late invalid UTF-8 was refused in English and German while preserving the previous edited model. WebIFC 0.0.81 independently verified all 52 or 17 records in six exact browser downloads (`20261228T173717834Z-4965-lo1xmz`).

Guarded source install (`20261228T173752649Z-5833-8d4vry`), strict ordinary TypeScript (`20261228T173817325Z-6419-g022cw`), ordinary build comparison (`20261228T173824047Z-6550-w2qz1c`), Pages stage (`20261228T173830101Z-6907-8rzn5u`) and independent installed check (`20261228T173835112Z-7089-dnooe1`) matched eight files, 6,353,014 bytes and manifest `480f1443d158edd0f57c8979febed5eb7120c51fd1e33c00457e573da36d6c6c`.

## Measured worker time

Eleven alternating warmed trials using the exact R145 and R146 workers and valid 1 MiB inputs with preview disabled measured 8.65 ms versus 9.38 ms median for IFC4 and 8.28 ms versus 8.44 ms for IFC2X3 on this host (`20261228T173920495Z-8263-z31m0u`). A terminal-complete repeat measured 12.73 ms versus 10.78 ms for IFC4 and 8.00 ms versus 6.58 ms for IFC2X3 (`20261228T173959856Z-9238-8rjzcv`). The medians varied between readings. The tested reduction is one whole-file text materialization per accepted input.
