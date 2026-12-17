# Reparenting into a Transformed Raster Group

Headed Chromium run `20261213T171257018Z-28038-kz1mip` passed on 6186. The public Inspector moved an empty group by +13 X without affecting the document image. The layer tree’s **Move selected layer into group** control moved the selected image into that group. The public tree reported the new depth and the compositor confirmed the exact parent and child IDs and unchanged image asset. A separate Sharp pixel oracle matched the full 512 × 512 export after the move and after Undo and Redo. The translated PNG SHA-256 was `ea49be6ebcc11ecde61dfa3ce97b5bbed2dd2b81b85f420ab224ece627129597`. [Browser fixture](transformed-group-reparent-browser.ts).

## Pointer drag

Headed Chromium run `20261213T172526572Z-54570-1kjr1u` repeated the same setup using the visible drag handle and a pointer drag into the translated group. Exact group and child IDs, public tree depth, retained asset, complete RGBA, Undo and Redo matched the accessible-control run. [Pointer fixture](transformed-group-drag-browser.ts).
