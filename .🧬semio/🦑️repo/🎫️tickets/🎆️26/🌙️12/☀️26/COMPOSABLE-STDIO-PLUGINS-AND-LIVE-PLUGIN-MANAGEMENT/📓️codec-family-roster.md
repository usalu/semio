# Native codec family roster

Audit of artifact `🧩️composition/🔣️.json` contributions: group each native factory by the distinct `apps[].owner` in its own artifact contribution. There are 35 factories: AVI and MP4 already belong to `stdio-video`, leaving 33 under `stdio` awaiting their app-family split.

| App owner | Factories (suffixes of `stdio.native.*.v1`) | Count |
|---|---|---:|
| stdio-image | bmp, svg, jpg, tiff, png, gif.87a, gif.89a | 7 |
| stdio-mesh | stl, ply, las, gltf, obj | 5 |
| stdio-text | html, xml, txt, json | 4 |
| stdio-cad | dxf, step, dwg | 3 |
| stdio-documents | pptx, idml, docx | 3 |
| stdio-office | xlsx, csv, tsv | 3 |
| stdio-media | wav, mp3 | 2 |
| stdio-binary | deflate, zip | 2 |
| stdio-pdf | pdf, pdf17 | 2 |
| stdio-bim | bcf | 1 |
| stdio | md | 1 |
| stdio-video | avi, mp4 | 2 |

No native-bearing contribution has apps owned by multiple families. JSON has the only explicit nonempty `openTargets`: `stdio.native.json.v1` selects editor `stdio.json.editor`; preserve it when moving the factory. GIF and PDF have two native factories each, so artifact counts do not equal factory counts. MD's authored app owner is `stdio`.
