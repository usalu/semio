# PDF rectangle clipboard placement

The PDF 1.7 clipboard accepts positioned text and single solid RGB or gray rectangles. Rectangle fragments retain the source path coordinates, affine transformation, and fill and stroke settings. Paste translates the whole fragment so the requested bounding-box anchor lands on the supplied PDF point. Cut checks the entire selection before staging mutations. Images, compound paths, rectangles with clipping, and unsupported paints cause the whole clipboard operation to fail.

The new native regression copies and cuts a sheared rectangle, rejects a mixed rectangle/image selection, and pastes the rectangle at a top-right anchor. It checks the reopened bounding box and affine matrix, both colors, line width and join, and survival of the original image and text.

The existing Content acceptance sweep now includes English and German rectangle clipboard steps. It selects the source rectangle by a real canvas click, copies it through Actions, and submits the Paste form with Top Right and PDF position `[550, 460, 0]`. The pre-change guest selected the correct 200 × 100 red and black rectangle, and the form executed. Copy and Paste were refused, and the destination remained white. The revised sweep passed the focused repository TypeScript check.

The saved-file oracle independently reads rectangle and transform operators through pypdf, checks bounds and paint through PyMuPDF, and compares the original and relocated fill and stroke at 1× and 2×. It verifies unchanged pixels everywhere else and unchanged extracted text. A PyMuPDF-authored positive control passed, and a one-point anchor error was detected. The browser also samples the expected red interior after reopening the downloaded file.

The current native page editor suite passed all 81 tests, including the sheared rectangle with the nondefault anchor and both text clipboard tests. The freshly built editor component passed all five browser checks in each language on the isolated native host. Both runs copied a red rectangle with its black stroke, pasted it at the requested top-right anchor, saved, reopened and checked the rendered destination. Both PDF files were byte-identical, 5,455 bytes with SHA-256 `0f8593cc17cb9e9b2eb63a3d54f7b809fce726d46ba99006da25022f38ea7ed5`. The first German attempt hit a guest deadline while opening the source during the parallel thesis run. Its retry succeeded after the thesis check reached retirement.

## Changed files

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📋️clipboard/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf17/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪪️window-action-panel/🟦️.ts`
- `sweep-content.ts`
- `oracle-content.py`
