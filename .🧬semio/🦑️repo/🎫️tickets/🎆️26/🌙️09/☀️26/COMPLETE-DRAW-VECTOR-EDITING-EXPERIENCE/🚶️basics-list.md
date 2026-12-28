# 🚶️ basics: every basic function, one real input, one proof from the document or export

Sources: the drawing editor manifest (keys, tools, operations, commands), framework clipboard/selection actions, inspector sources, context menu, export/import format constants. The walk also collects what the running page offers (toolbar, command list, inspector ids) and names every id this list does not cover.

288 rows.

## keys (61)

`mod+z → undo` · `mod+shift+z → redo` · `mod+alt+n → newDrawing` · `escape → canvasEscape` · `mod+shift+a → clearSelection` · `mod+alt+a → clearSelection` · `mod+alt+] → bringToFront` · `mod+alt+[ → sendToBack` · `mod+alt+shift+l → unlockAll` · `mod+alt+shift+h → showAll` · `mod+u → setSnapObjects` · `mod+shift+u → setSnapGrid` · `mod+g → group` · `mod+shift+g → ungroup` · `mod+alt+g → makeClippingMask` · `mod+alt+shift+g → releaseClippingMask` · `mod+d → duplicate` · `mod+alt+shift+] → moveIntoGroup` · `mod+alt+shift+[ → moveOutOfGroup` · `mod+] → bringForward` · `mod+[ → sendBackward` · `mod+shift+] → bringToFront` · `mod+shift+[ → sendToBack` · `shift+h → flipHorizontal` · `shift+v → flipVertical` · `mod+shift+l → lock` · `mod+shift+h → hide` · `mod+j → joinPaths` · `mod+k → combinePaths` · `mod+alt+shift+k → releaseCompound` · `mod+shift+v → paste` · `mod+shift+o → outlineStroke` · `mod+alt+c → copyStyle` · `mod+alt+v → pasteStyle` · `mod+e → flattenBoolean` · `mod+= → zoomIn` · `mod+- → zoomOut` · `mod+0 → zoomActual` · `shift+1 → fitDrawing` · `shift+2 → fitSelection` · `enter → canvasCommitDraft` · `delete → deleteSelection` · `backspace → canvasDraftBackspace` · `arrowleft → nudgeSelectionLeft` · `shift+arrowleft → nudgeSelectionLeftFast` · `arrowright → nudgeSelectionRight` · `shift+arrowright → nudgeSelectionRightFast` · `arrowup → nudgeSelectionUp` · `shift+arrowup → nudgeSelectionUpFast` · `arrowdown → nudgeSelectionDown` · `shift+arrowdown → nudgeSelectionDownFast` · `tab → gestureNext` · `shift+tab → gesturePrevious` · `mod+shift+d → duplicateAgain` · `mod+b → toggleBold` · `mod+i → toggleItalic` · `mod+a → selectAll` · `mod+x → cut` · `mod+c → copy` · `mod+v → paste` · `mod+y → redo`

## tools (21)

`selectLasso` · `selectDirect` · `editNodes` · `pen` · `pencil` · `brush` · `eraser` · `text` · `shapeRect` · `shapeRoundedRect` · `shapeEllipse` · `shapeLine` · `shapePolygon` · `shapeRegularPolygon` · `shapeStar` · `shapeArc` · `shapeSpiral` · `eyedropper` · `booleanCombine` · `trace` · `transformMove`

## selection operations (62)

`group` · `duplicate` · `delete` · `ungroup` · `makeClippingMask` · `releaseClippingMask` · `bringForward` · `sendBackward` · `bringToFront` · `sendToBack` · `alignLeft` · `alignCenter` · `alignRight` · `alignTop` · `alignMiddle` · `alignBottom` · `distributeHorizontal` · `distributeVertical` · `toPath` · `flipHorizontal` · `flipVertical` · `lock` · `unlockAll` · `hide` · `showAll` · `invertSelection` · `joinPaths` · `combinePaths` · `releaseCompound` · `attachTextToPath` · `detachTextFromPath` · `toggleBold` · `toggleItalic` · `cutPath` · `setX` · `setY` · `setWidth` · `setHeight` · `setRotation` · `setSkew` · `spaceHorizontal` · `spaceVertical` · `alignLeftToArtboard` · `alignCenterToArtboard` · `alignRightToArtboard` · `alignTopToArtboard` · `alignMiddleToArtboard` · `alignBottomToArtboard` · `distributeHorizontalToArtboard` · `distributeVerticalToArtboard` · `alignLeftToKey` · `alignCenterToKey` · `alignRightToKey` · `alignTopToKey` · `alignMiddleToKey` · `alignBottomToKey` · `duplicateAgain` · `leaveGroup` · `searchLayers` · `renameLayer` · `moveIntoGroup` · `moveOutOfGroup`

## commands (26)

`newDrawing` · `importDocument` · `importSvg` · `importPdf` · `importImage` · `combineBoolean(union,subtract,intersect,xor)` · `flattenBoolean` · `outlineStroke` · `offsetPath` · `simplifyPaths` · `previewPathOperation` · `copyStyle` · `pasteStyle` · `zoomIn` · `zoomOut` · `zoomActual` · `fitArtboard` · `fitDrawing` · `fitSelection` · `setGridVisible` · `setRulersVisible` · `setSnapObjects` · `setSnapGrid` · `fitArtboardToDrawing` · `addLayer` · `setActiveExample`

## inspector fields (63)

`setX` · `setY` · `setWidth` · `setHeight` · `setRotation` · `setSkew` · `name` · `opacity` · `blendMode` · `fill.type` · `fill.color` · `fill.alpha` · `fill.rule` · `stroke.enabled` · `stroke.color` · `stroke.width` · `stroke.cap` · `stroke.join` · `stroke.miter` · `stroke.dash` · `stroke.dashOffset` · `stroke.align` · `stroke.startArrow` · `stroke.endArrow` · `layerBlur` · `shadow.enabled` · `shadow.color` · `shadow.opacity` · `shadow.blur` · `shadow.offset` · `isolation` · `maskMode` · `text.content` · `text.size` · `text.family` · `text.weight` · `text.italic` · `text.align` · `text.lineHeight` · `text.letterSpacing` · `text.boxWidth` · `text.pathSide` · `text.pathOffset` · `image.crop` · `image.size` · `image.replace` · `image.reset` · `boolean.operation` · `trace.threshold` · `trace.simplify` · `artboard.width` · `artboard.height` · `offset.distance` · `offset.join` · `path.simplify` · `node.position` · `node.type` · `polygon.points` · `guides.add` · `guides.move` · `guides.lock` · `guides.remove` · `guides.clear`

## layer panel and context menu (18)

`layers:select-row` · `layers:toggle-visible` · `layers:toggle-locked` · `layers:drag-reorder` · `layers:duplicate` · `layers:delete` · `layers:drop-from-catalogue` · `context:delete` · `context:copy` · `context:cut` · `context:paste` · `context:pasteInPlace` · `context:pasteInFront` · `context:pasteBehind` · `context:copyAsSvg` · `context:copyAsPng` · `context:replaceImage` · `context:selectHere`

## files and formats (18)

`export:svg` · `export:png` · `export:pdf` · `export:json` · `export:dxf` · `export:dwg` · `export:txt` · `import:svg` · `import:pdf` · `import:json` · `import:dxf` · `import:dwg` · `import:txt` · `import:png` · `save-semio` · `open-semio` · `new-document` · `reload`

## pointer and live (19)

`move-drag` · `scale-handle` · `rotate-handle` · `node-drag` · `pen-draft-commit` · `held-arrow` · `arrow` · `arrow-shift` · `zoom-wheel` · `pan-space-drag` · `pan-wheel` · `marquee` · `shift-click` · `alt-drag-copy` · `text-edit` · `slider-live(opacity)` · `slider-live(strokeWidth)` · `slider-live(blur)` · `colour-picker`

## Gaps by reading (not tried)

1. Arrow keys: each step and commit gets a fresh session, so arrows very likely move nothing (a063, list `held-arrow-key`).
2. Live preview while dragging opacity, blur or shadow shows nothing for the same reason; other fields have no canvas preview at all.
3. No `mod+s` or `mod+o` found in the editor or framework manifest: saving and opening are menu only.
4. No export format `semio`: the own format goes only through the shell's save/open.
5. No command of its own for importing `dwg` or `txt`, though both are listed as import kinds.
6. No command to rename a layer found; only the inspector's name field, if it is one.
7. No key for rotating; only the handle and the 90° operations.
