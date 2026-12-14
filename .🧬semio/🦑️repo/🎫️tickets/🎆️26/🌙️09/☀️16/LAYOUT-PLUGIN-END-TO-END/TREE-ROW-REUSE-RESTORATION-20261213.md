# Tree Row Reuse Restoration

The missing Renderer owner now snapshots ordered scope and row inputs, compares them with Object.is, retains only the previous completed walk and current walk, and clears the walk's DOM-key and pick maps. TreeWalkContextV1 exposes the owner to its existing caller.

The language-neutral JSON walk vectors are exercised against both the owner and an independent SQLite walk oracle. Bun's identity assertions cover object identity, NaN, signed zero, order, scope invalidation, input mutation, pruning, and map clearing. The pre-implementation run 20261213T060211775Z-97009-zeufb8 failed on the missing module. Run 20261213T060308301Z-97791-ajhrrx passed all three owner tests. The owner-only typecheck passed in run 20261213T060324644Z-98122-52zxac.

The same run replayed the four original-media files from 20261213T054419617Z-87008-ax70h9: the missing import was resolved, and 12 non-Renderer cases passed; Renderer still failed to load because ShellHost/dock-assembly/🟦️.ts:17 declares sessionRef twice. The repo test-file route independently failed before execution because its shared policy rejects /pool (run 20261213T060059128Z-96052-j72ejn); repo tools exec --light was used for the focused replay.
