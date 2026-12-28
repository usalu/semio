# 🎯️ Select same and ⚓️ node alignment (first update)

Lists: `🧾️edits/select-same.json` (15 edits), `🧾️edits/anchor-align.json` (8 edits). Not compiled, no test run. The new source files are already in the tree, unmounted.

## Overlap with the hand plans
`🧵️plan-regions.md` section C (select same) and the anchor-alignment part of `🧵️plan-tools.md` section 8 are replaced by these lists. Skip those parts when the plans are applied, or labels and mounts appear twice.

## Differences from the plans
- Select same also compares opacity and font (family, weight, italic). Ids: `selectSameFill`, `selectSameStroke`, `selectSameStrokeWidth`, `selectSameOpacity`, `selectSameFont`, `selectSameType`, `selectSameAppearance`. A selection without the property is left as it is.
- Nodes can also be distributed (`distributeAnchorsHorizontal`, `distributeAnchorsVertical`, three or more). Node buttons are in the inspector's node selection and the command palette, not in the context menu (the menu does not know which nodes are selected).
- The older `admit-edit` size guard is not mounted, so these edits do not use it.

## Walk journeys for a305ce9a8e1c88253
Close the Command/Export panel before every click or drag on the canvas.

1. **Select same fill.** Draw three rectangles A, B, C. Give C another fill colour. Click A. In Inspection, Arrange, press "Select Same Fill" (DE "Gleiche Füllung auswählen"). Expect the status to read 2 selected: A and B.
2. **Select same from the palette.** Set B to opacity 0.5. Click B, open the command palette, run "Arrange Selection" with "Select Same Opacity". Expect only B selected.
3. **Select same in the context menu.** Click A, right-click it, choose "Select Same Type". Expect A, B and C.
4. **Select same font without text.** Click a rectangle, run "Select Same Font". Expect the selection unchanged.
5. **Align nodes.** Draw an open pen path with three anchors at different heights. Choose Edit Nodes, marquee all three anchors. In Inspection press "Align Nodes Top" (DE "Knoten oben ausrichten"). Expect the three anchors at the same y in the exported JSON, one history row, the anchors still selected. Undo restores the path.
6. **Distribute nodes.** Same path with uneven spacing in x, three anchors selected: "Distribute Nodes Horizontally". Expect equal x gaps, the two outer anchors unmoved.

## 📏️ Measure tool (list `measure`, 30 edits, not compiled, no test run)

Drag between two points: length, angle (degrees, counter-clockwise on screen), width and height in document pixels (the document has no other unit). Snaps like the shape tools (nodes, edges, grid); Shift keeps 45° steps. The line stays in the window until the next press; nothing is stored in the document. Key `m`. The Alt-hover distances of the plan are not part of it.

### Walk journeys
1. **Measure a distance.** Press `m`, drag from (0.2, 0.2) to (0.5, 0.2) of the canvas. Expect a line with a readout, a message with length, 0°, width and height 0, and the exported document unchanged, no history row.
2. **Snap to a node.** Draw a rectangle, press `m`, drag from one corner to the opposite corner. Expect width and height equal to the rectangle's in the inspector.
3. **Constrain.** Drag with Shift held at about 40°: the readout says 45°.
4. **Clear.** Click without dragging: the line disappears. Press `v`: no line either.
5. **Keyboard.** Press `m`, Enter, arrow keys, Enter: same readout.

