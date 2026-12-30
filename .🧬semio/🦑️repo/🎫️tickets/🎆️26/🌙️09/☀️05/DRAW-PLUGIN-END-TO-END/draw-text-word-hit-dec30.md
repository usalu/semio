# Canvas text word hit

The canvas text overlay used the nearest caret stop for double-click word selection. Clicking the right half of a word's final glyph could therefore select the following newline or collapse at the document end. Mounted red cases reproduced both failures in 20261230T041152474Z-42815-4al2eh.

Word and paragraph multi-clicks now ask the shared text geometry for the cluster containing the point, while ordinary caret clicks and drags keep nearest-stop behavior. The same geometry supports line and curved baselines; an outside point retains the existing nearest-stop fallback. The neutral hit fixtures are schema checked and the straight-text expectation uses D3 bisect and Intl.Segmenter independently. The mounted suite passed 27/27 in 20261230T041256917Z-77949-swamb5, including straight and curved word hits and the unchanged single-click test. No browser or physical input device was run.
