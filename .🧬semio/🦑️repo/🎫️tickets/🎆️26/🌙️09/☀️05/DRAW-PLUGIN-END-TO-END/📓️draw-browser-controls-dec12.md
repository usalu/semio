# Draw Browser Controls, December 12

The ordinary React editor was served at port 6128. Before and after each run, the runner verified the published component identity `b2f84991e90131692cd80a90802ef6f62b04ebcc0a2d40bdd5a4b65c8aa7ed8a` and the browser cores. The tests used an isolated Headless Chromium context with explicit English or German locale.

## Catalogue to Layers

Both panels initially shared the top-left dock. Opening Catalogue hid Layers, and the first probe stopped before the drag. The corrected probe moved the Catalogue tab to the top-right with its actual pointer handle. It opened both panels and dragged Catalogue's named Ellipse row to the top edge of the demo layer group. Trusted pointerdown, dragstart and drop occurred. The trusted drop carried the Draw layer-kind MIME and the new ellipse appeared immediately before the target with a distinct ID. English took 2.433 s and German took 2.874 s including re-docking and verification. Each was one run with zero faults. The ordinary product source did not change.

Evidence directories under `🗑️generated/performance-dec10` are `fresh-redock-catalogue-ellipse-en` and `fresh-redock-catalogue-ellipse-de-de`. The control is step 43b in `journey-layers-arrange-28.mjs`.

## Same-document Commands pane

The Drawing window Actions pane opened correctly and listed four eligible actions. The published editor descriptor lists Copy, Cut and Paste in its Commands roster under Edit. The commands have `inPalette: true`, localized labels and no declared arguments. The previous Actions-pane test timed out because it targeted a different UI surface.

The corrected browser test selected the named red demo layer, clicked the Edit command rows to Copy and Paste, verified a distinct selected layer with the same name, clicked Cut to remove that exact pasted identity, and verified Undo for the cut and paste individually. English passed in 7.932 s and German in 8.355 s including pane setup and assertions. Both reported zero faults. The separate keyboard Paste/Cut control remains independent. This test stayed in one Draw document.

Evidence directories under `🗑️generated/performance-dec10` are `fresh-drawing-actions-pane-en-en` `fresh-drawing-commands-edit-en`, and `fresh-drawing-commands-edit-de-de`. The executable test is step 31 in `journey-layers-arrange-28.mjs`.

## Delete and Backspace after Paste

The isolated ordinary English run of step 33 passed in 5.431 s. It copied and pasted a named demo layer within the same document, confirmed the new selection, removed the pasted layer using Delete, restored the layer and selection by Undo, then repeated with Backspace. Undo of the original paste restored the initial layer count. This follows the earlier independent test of the two trusted key events on hand-drawn rectangles. The broad sequence was still running when this isolated evidence was recorded.

The report is in `fresh-drawing-delete-paste-control-en` under the same evidence directory.
