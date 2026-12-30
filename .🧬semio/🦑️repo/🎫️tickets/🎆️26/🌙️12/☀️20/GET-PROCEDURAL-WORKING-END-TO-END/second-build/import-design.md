# Large file import, design (second build)

## Found, decides the order
- A mesh value is inline JSON; any node after the importer gets it inside a request (64 KiB, `GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES`), an answer holds 8 MiB. So **output references are part of the STL slice**, not a later step.
- `brep` mesh operators stop at 100 000 triangles (`mesh-operator-io` `LIMIT`), about 5 MB binary STL. `BinaryMeshSource` takes base64 text up to 16 MB.

## Bytes
1. Picker or drop: the shell writes the file into the blob store with `byteTreeWriter` (64 KiB leaves; `440`-`443`). Progress and cancel in the Task Manager; nothing is dispatched before all leaves are stored.
2. `importDocument`/`importDrawing` take `{file:{root,byteSize,mediaType},name}` and make one edit: `Widget::InputContent`, importer node, wire.
3. `ContentGate` per app instance holds the evaluation back and feeds the extension over the binary lane (`c4a`): body at most 61 440 B, one call per file under way, the receipt releases the next (back pressure). Cancel stops feeding and releases.
4. The importer reads `ContentStore` in 64 KiB pages, one bounded step per turn, `decoderVersion` in the cache key.

## Results never inline
- An importer answers `{"$schema":"mesh","source":{root,byteSize,mediaType},"format":"stl","triangles":n,"bounds":[..]}` (2D: the same for a scene).
- Preview and export of an unmodified import read the **original** from the shell's blob store (binary STL is drawn as it is; OBJ, 3MF, STEP are converted once into a derived content the extension holds, read by `content.read {root,offset}`, 1 MiB pages, released with `content.release`).
- A modelling node resolves the reference in the extension, under its own triangle limit.

## Save and reload
The document and history hold the reference only. The original lives in the browser blob store (IndexedDB), content-addressed and append-only; no deletion while any history record names it. Sync and hub admission: `430`/`431`. A missing blob shows "Waiting for {name} to sync" / „Warten auf die Synchronisierung von {name}“.

## Limits and refusals
| | limit |
|---|---|
|Source file|64 MiB (STL, OBJ, 3MF, SVG, pictures), 32 MiB STEP (whole-buffer parse)|
|Import and preview|1 500 000 triangles|
|Modelling on an imported mesh|100 000 triangles (unchanged)|

- "“{name}” is {size} MB; {format} import takes at most {limit} MB. Reduce or split the file." / „„{name}“ hat {size} MB; der {format}-Import nimmt höchstens {limit} MB an. Verkleinere oder teile die Datei.“
- "“{name}” has {n} triangles; modelling takes at most {limit}. Decimate it in your modelling tool." / „„{name}“ hat {n} Dreiecke; Modellieren nimmt höchstens {limit} an. Reduziere sie in deinem Modellierwerkzeug.“

Memory and speed for 50 MB are targets, unmeasured.

## Series
`01` lane, `02` picker contract, `03` content widget, feed, delivery hosts (exist, uncompiled; they compile only together). `04` STL: importer reads content, answers a mesh reference; `05` import commands and gate wiring; `06` preview and export from the original; `07` codecs; `08` OBJ/3MF/STEP; `09` SVG, pictures. Channel version: raised once, with `07`. `04`-`09` are not written.
