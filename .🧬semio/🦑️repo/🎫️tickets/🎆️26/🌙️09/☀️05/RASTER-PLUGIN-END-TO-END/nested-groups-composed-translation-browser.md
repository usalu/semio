# Nested group translations

Headed normal React run `20261213T175325417Z-28113-ky0d3z` on port 6186 exited zero. The test created two root groups and moved the outer group +13 horizontally and the inner group −7 vertically in Inspector. Moving the empty groups preserved every pixel. The test then used the accessible layer-tree actions to move the inner group into the outer group and a patterned 32 × 32 image into the inner group. Both parent identities and the original image asset were preserved. The independent 512 × 512 RGBA oracle matched the composed translation and every state through two Undo and Redo steps.

The preceding run clicked the whole group row and triggered a move before the intended action. The verified version targets the group label explicitly and checks that both groups remain empty roots before nesting.

[Headed fixture](nested-groups-composed-translation-browser.ts)
