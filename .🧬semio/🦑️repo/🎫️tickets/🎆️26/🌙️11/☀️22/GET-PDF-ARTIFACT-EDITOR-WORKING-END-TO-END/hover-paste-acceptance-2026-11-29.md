# PDF Hover and Paste Acceptance

The feature matrix matches two localized hover assertions. Each moves the real pointer onto the second Text Layer row, observes its highlight and the absence of a highlight on the first row, checks that the Object Inspector has no selected text, and observes the highlight clear when the pointer moves away. Both passed in the English and German funded browser runs.

The Paste feature matches sixteen localized browser assertions. Text Copy, Cut and Paste preserve glyph placement and styling through Save and Reopen. A supported solid rectangle retains physical paint and geometry when pasted at the Top Right anchor. Both locales use the actual Paste form, check a red interior pixel at its requested destination, save and read the result through pypdf and PyMuPDF, then reopen and observe the painted rectangle again. All sixteen browser assertions passed. PDF clipboard support covers positioned text and single solid RGB or gray rectangles.

The native law copies two unequal rectangles positioned so their selection centroid, bounding-box center and original origin differ. It pastes at the Original, Centroid, Middle, Bottom Left, Bottom Right, Top Left and Top Right anchors and verifies both original and pasted rectangles after reopening each document. The acceptance gate runs the external oracle on the native test outputs. The oracle checks actual operands and transforms through pypdf and drawn rectangle bounds through PyMuPDF. It accepted a positive control authored by PyMuPDF and rejected a file where the centroid placement replaced the expected middle placement. The exact native test rebuilt from its checked source against a crate-hash-matched page-editor testkit and passed in 0.02 seconds. Both readers independently matched the pasted objects and preserved originals in all seven written PDFs.

## Select All clipboard regression

The isolated earlier guest outlined both source rectangles and the paper surface. Both Copy and Paste then returned `app.message` with “The operation was refused (app.message).” The Layers count stayed at two and no PDF was saved during that probe.

The actual topology passed `p0:paper`, `p0:v0` and `p0:v1` to Copy. Its page surface is a synthetic target for selection and the Inspector. The clipboard’s painted-object lookup rejected that first ID before inspecting either rectangle. Clipboard selection now recognizes the same in-range paper IDs as the Inspector and omits them before counting and resolving painted objects. Paper-only Copy and Cut return an empty-selection refusal. The same checks still reject out-of-range paper IDs and unsupported painted objects.

The exact native law reproduced the refusal against the old page editor. It passed after rebuilding the current page-editor crate from source and linking the same native law against it. The law exercises actual topology-driven Copy and Cut and confirms the seven anchors after encoding and reopening. PyMuPDF and pypdf independently confirmed all seven outputs again. The new English and German browser journeys use the real Select All, Copy, Paste, Save and Open controls with the two-rectangle fixture. Their verified guest run is serialized behind the thesis, history and authored encryption journeys.

## Changed Files

- [Acceptance feature matrix](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/acceptance-features.json)
- [Acceptance entry point](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/acceptance.ts)
- [Independent PDF oracle](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/oracle-content.py)
- [Native page editor tests](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🦀️.rs)
- [Native Paste anchor law](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/📋️paste-anchors.rs)
- [PDF clipboard selection](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📋️clipboard/🦀️.rs)
- [Shared paper target lookup](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🦀️.rs)
- [Object Inspector paper target](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🪟️windows/🦀️.rs)
- [Browser Clipboard sweep](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/sweep-content.ts)
- [Two-rectangle fixture](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/content-fixture.py)
