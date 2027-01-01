# Preview pointer capture

World3dHost now retires the gesture for the exact pointer whose capture leaves the viewport. It clears the pending selection, tool pick, surface brush and direct manipulation previews, then allows a fresh gesture. Capture transferred from a viewport child to the viewport itself preserves the contact. An unrelated pointer ending does not cancel the active edit. Deliberate capture handoff during pinch leaves the multi-touch recognizer in charge.

The mounted renderer suite passed all 65 tests in `20261231T191242859Z-55492-8dl656`, including lost capture before a tap or face release, unrelated capture loss and cancellation, local capture handoff, and a fresh tap after cancellation. Independent SQLite fixtures and the acceptance contract passed 31 tests and 577 assertions in `20261231T191242861Z-55494-8kbqok` and React DOM independently delivered the descendant's loss event to the host capture listener in `20261231T191028944Z-24244-vb42i2`.

Browser acceptance receipt version 27 requires a trusted mobile capture loss before touch release and unchanged preview selection. The acceptance script parsed in `20261231T191242859Z-55491-uj5425`, the publisher cut passed `20261231T191317887Z-63725-rtnngh`, and isolated staging passed `20261231T191242863Z-55493-fkwems`. The real candidate and browser receipt are still pending.

A concurrent model conversion change had mounted an import for a missing OBJ source validator, blocking renderer test discovery. The validator now exists and is part of the current publisher cut. The independent schema and actual OBJ/MTL writer-to-GLB-reader round trip passed in `20261231T191245174Z-56151-rt4afw`.

The local capacity audit found that all six admitted grants and twelve queued requests had live owners. At that sample, headroom was negative 1,392 MB and still negative 636 MB after allowing for the managed grants. No deadlocks or idle grants were listed. The release PID was still queued and no candidate directory existed. [Local audit](release-fleet-source-view.md)
