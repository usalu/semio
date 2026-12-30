# Gallery acceptance contract audit

The composed fixture names, counts and outer component labels agree with the current authored sources. The Market Square and Forest Pavilion member names do not overlap. The archive action opens a new document/app instance through ShellHost's document transfer owner; native text import replaces or appends within the current editor through the staged media owner.

Two acceptance assertions are missing:

1. `catalogue-combine-text` tests undo of duplication before export, but does not undo the later 81-object native text replacement. After the restore, assert one Undo restores the previous five-object House and one Redo restores all 81 objects and both nested hierarchies. This exercises the actual user-visible transaction boundary rather than only the emitted mutation list.
2. Archive restore currently waits for the expected rendered object count but does not assert the new active document identity or that the prior House document remains available. Check the document tab/identity and reopen the previous document before returning to the restored archive, then verify its hierarchy. This matches the separate archive owner contract.

The journeys now perform these assertions: native text restore checks one undo and redo against the full geometry/paint snapshot; archive restore compares active document identities, switches back to the original House, and reopens the imported document. The existing final native export verifies the reopened hierarchy. Browser execution is pending, so these assertions are not yet observed results.
