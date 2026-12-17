# Retained model reader scope mismatch

Run 20261213T133419656Z-90218-2zecg5 finished the fresh CAD component driver, then failed Published component model required: cad. In fresh-component/🟦️.ts:366 the outer retained variable is the issued retained selection. The consume callback at :374 redeclares let retained=0 for observation bytes, shadowing that selection. Consequently retained?.claim at :378 reads an undefined property from the numeric accumulator and withComponentModelV1 receives no retained claim.

The reader then projects the ordinary products root, whereas the producer published under the authenticated source-cut root. Actual ordinary model directory .cache/b/p/m/browser/release/component-models/43f7aeacc6bf1db2c4ec3e32 is absent; the source-cut directory .cache/b/p/m/c/6749cb1e0dee33adbba1c8aa1b12982c8c6b0391b4124c249dc2162c52d7110c/browser/release/component-models/43f7aeacc6bf1db2c4ec3e32 contains head.json and generation 3f88f6d69670991f66bc9d98.

Rename the inner byte accumulator and preserve the original retained claim into the model reader. A focused test should exercise actual reader selection for retained and ordinary routes and verify the caller forwards its real claim. No source was changed in this audit.
