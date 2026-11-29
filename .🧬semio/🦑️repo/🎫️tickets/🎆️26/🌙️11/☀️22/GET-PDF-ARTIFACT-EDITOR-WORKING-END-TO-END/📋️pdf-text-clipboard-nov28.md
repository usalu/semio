# PDF 1.7 text clipboard

The PDF editor and shared PDF 1.7 subset kit use the same clipboard hooks for visible text selections. Copy publishes Unicode text and a bounded structured fragment. Cut uses the existing text deletion logic to keep the following text's cursor position. Paste authors positioned text in the document and retains the paint order of the original operators.

Two preservation gaps in the initial implementation had direct rendering consequences. It flattened PDF `TJ` text arrays and lost their internal adjustments. It also appended text after the page's existing graphics state, inheriting transforms, clipping and text parameters. The clipboard now preserves the text array's internal adjustments, uses the already resolved origin for any leading adjustments, and isolates unguarded original operators once before appending new text. A native test exercises adjusted text and three successive pastes onto a page with a residual transform, scale and rise.

The renderer had converted the copied fragment's byte array to floating-point numbers when it encoded the Paste invocation. The guest correctly expects exact bytes and refused the fragment as `clipboard.paste.empty`. The invocation boundary now restores unsigned integer Pack carriers for clipboard bytes and preserves the placement numbers' original representation. The complete renderer action-panel suite passed 23 tests, including the Pack regression. The focused renderer type check passed.

The existing Content sweep tests Copy, Paste from Actions, Cut, Paste by keyboard shortcut, Save and Reopen. All ten functional checks passed across English and German. Both saves produced the same 5,789 bytes with SHA-256 `c696c5872d733a74a4b44db673dc41fd6135eaeeba4dfe47ac32329c006fcd2b`. PyMuPDF and pypdf confirmed identical glyph positions and style for the two copies and preserved remaining text, page geometry, paths and image placements. The oracle passed an independent duplicate control and rejected the unchanged single-copy fixture. The two standalone console verdicts recorded a separate Details surface failure, 129 nodes for a 128-node surface budget.

The updated PDF 1.7 editor component passed all twelve clipboard verdicts across English and German, including both console checks. This isolated browser run loaded the new editor with the previous installed descriptor. After submitting the Paste form, the scenario reselects the original at a measured position on the PDF canvas and verifies the Inspector text before Cut. The Text layer engagement pane had covered the pointer target on both desktop widths. The two current downloads are byte-identical at 5,567 bytes with SHA-256 `5f962ab262fe488ab9a876281cb76e4dc304a3818526cbb4114f716aa901694d`. Both independently reopen with the original glyph positions and style, two copies, and preserved surrounding page content.

The companion English and German selection steps check the pointer pick, accessible text-layer row, clear, Select All, and Shift-click under both selection modes. PyMuPDF independently confirmed the first page's two text runs, two vector objects and one image lie inside the five sampled regions. The test derives coordinates from the rendered paper, folds cover panes when they obscure a requested click, and opens a 2,400-pixel desktop viewport so all five objects are visible with the rail open. A 1,600-pixel viewport left the second text outside the narrow canvas at actual size. The sweep matches the deliberately refused granularity action by its exact fault code and localized alert.

The updated isolated browser passed all 22 selection and hover checks across English and German, including clean consoles. Select All produced 772, 398, 1,200, 990 and 640 matching outline pixels in the five regions in both languages. The captured canvases also show the paper boundary in blue. The related hover report records the real pointer enter and leave proof.

The earlier native compile diagnosed a missing serde dependency and two conversions from a framework Fault that does not implement Display. The manifest now declares serde, and the conversions use the fault message. Both clipboard unit tests pass. The existing LoPDF oracle found four `TJ` arrays in the saved kerning case, and the reopened document kept the programmed positions and widths. The focused selection outline test also passed. The complete current native page-editor suite passed all 80 cases with its package fixture directory set through `CARGO_MANIFEST_DIR`.

## Changed paths

The repository paths cover the fleet install boundary, the removed temporary Rust diagnostics, PDF text editing and incremental Save, the acceptance scripts, and the ticket reports. The temporary browser probes, captured outputs and repaired local dependency links are generated workspace state.

```text
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪪️window-action-panel/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🧪️tests/🪢️relocation.json
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧰️store-replacement-initializer-and-retirement/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf17/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📋️clipboard/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧮️content-ops/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖱️object-edits/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/💾️native-save/🧷️increment.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/💾️native-save/🧪️tests/🔬️original-save/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📤️export/🪡️graft/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📝️native-page-edit/🔣️.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/journey-kit.ts
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/pdf-pane-journey.ts
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/sweep-content.ts
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/oracle-content.py
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/real-world-oracle.py
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/probe-local-pdf-peers.ts
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/thesis-graft.rs
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/thesis-graft-build.py
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🌐️pdf-browser-nov28.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🎓️incremental-thesis-save-nov28.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/📋️pdf-text-clipboard-nov28.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/📐️pdf-rectangle-clipboard-nov28.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🤝️pdf-local-peer-audit-nov28.md
```
