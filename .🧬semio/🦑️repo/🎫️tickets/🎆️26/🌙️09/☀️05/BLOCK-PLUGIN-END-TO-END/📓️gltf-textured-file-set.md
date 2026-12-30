# Explicit textured glTF file set

The language-neutral `file-set-texture.json` fixture declares a triangle with position and UV accessors in an external BIN and a separately selected two-by-two RGBA PNG with red, green, blue and white pixels. The material references that image through a base-color texture. Both companion names exercise percent-encoded URI resolution.

The existing browser model-file/action route test now selects the document, BIN and PNG, checks that omitting the PNG is refused, and checks that the produced GLB embeds the exact PNG bytes. `pngjs` independently decodes its dimensions and RGBA pixels; Three.js independently checks the produced GLB's positions, UVs and material-to-texture linkage. Three's image loader is stubbed for the Node test, so this is not evidence of mounted GPU texture rendering. The targeted test passed `20261229T204559802Z-12270-s8ykf3`.

The existing stdio file-set oracle also checks the original textured fixture with Three.js and pngjs (`20261229T204535789Z-10782-m76ys8`). An initial test invocation failed because the Node test harness lacked browser `self`; the harness now installs it only around the Three.js parse and restores it afterwards. No runtime product code was changed.


## Browser decoding of the mounted test payload

The extended mesh chooser test selects the authored glTF, external BIN and external PNG together on both Block routes. It requires a single newly projected mesh and no HTTP companion request. glTF-Transform decodes the placed GLB's positions, UVs and base-color texture linkage. The extracted texture must byte-match the selected PNG. Chrome's image decoder then checks the 2 × 2 RGBA colors. Selecting the model and BIN again without the PNG must leave the scene unchanged and show the missing-resource feedback. The strict release includes this case.

The conversion and independent Chrome image-decoder oracle passed against live model-file source (20261230T002816274Z-83950-yyiqg8). This verifies exact material and image data in a real browser decoder. The mounted editor case remains pending, so render pixels and the mounted chooser are not yet established by this check.
