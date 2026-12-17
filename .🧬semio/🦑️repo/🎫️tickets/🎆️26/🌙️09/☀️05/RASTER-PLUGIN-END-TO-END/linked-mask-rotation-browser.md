# Linked mask rotation

Headed normal React run `20261213T182459092Z-9782-dcwgqk` exited zero on 6186. The test created a linked 7 × 5 marquee mask on a 32 × 32 layer and set Mask Rotation to +90° in Inspector. The linked mask key stayed identical, the resulting transform matched the independent positive-rotation matrix, and the complete 512 × 512 export matched the asymmetrical expected footprint. Undo and Redo restored the complete exact images.

[Headed fixture](linked-mask-rotation-browser.ts)
