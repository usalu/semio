# PDF Image Replacement

The English and German funded browser journeys both passed all ten assertions. The earlier pointer-based probe missed the original image and therefore never opened its Replace Image action. The repaired journey folds the expanded engagement panels with their visible controls and selects the original image by its localized Layers row. The Object pane reports the original selection at x 400, y 562, width 80 and height 80 before the real PNG chooser opens.

The fixture starts with a blue 8 × 8 image and receives a second red 6 × 4 image. Replace selects the original image and loads a green 10 × 5 PNG. Both readers see the replacement and its inverse through Undo and Redo. PyMuPDF checks both image placements and the selected image pixel color. pypdf follows page paint operations to the XObject dictionary and independently checks the painted image dimensions.

Each language produced a 5,315-byte final Save File output, reopened it, and showed the same localized layer rows, including `SemioImage1` and `SemioImage2`, with no console faults. The generic canvas screenshot comparison differed across reopen in both languages. The saved image placements, colors, dimensions and layer identities provided the persistence checks.

## Changed Files

- [Browser image journey](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/sweep-content.ts)
- [Independent PDF oracle](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/oracle-content.py)

The targeted TypeScript check passed. The browser run recorded 20 passing assertions in `history-image-replace-folded/journey.json` under the ticket’s generated directory.
