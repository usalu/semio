# Component preview regression

The focused renderer test initially failed to load because it imported `componentPreviewTargetsV1`, while the renderer implemented the same precedence inline: an explicitly supplied `componentTransforms` array takes priority, including an empty array, and otherwise the single `componentTransform` is used. The shared producer now exports that selection contract and both live renderer call sites use it.

Once the import loaded, the single and multiple cases failed because `selections.json` selected vertex IDs 7 and 8 while `case.json` contains IDs 1–4. The selection fixture now uses IDs 2 and 3, exercising actual preview updates against the existing mesh.

The direct focused test run `20261228T035115246Z-16359-w2ddln` passed all 9 tests and 318 assertions. It exercises Three.js geometry alongside the JSON fixtures, including single, multiple and explicitly cleared selections. The preceding run `20261228T035055077Z-14380-ywmdl8` demonstrated the fixture failures after the missing export was fixed.
