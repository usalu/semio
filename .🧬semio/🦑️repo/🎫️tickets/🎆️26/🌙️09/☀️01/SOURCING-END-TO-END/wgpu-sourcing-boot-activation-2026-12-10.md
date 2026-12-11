# Sourcing WGPU Boot Activation

The managed Sourcing WGPU startup now uses the same required-component admission as Generation3D. A missing or stale boot member is checked and refreshed through the established retry route. Once the source-bound renderer is ready, the startup checks the required component receipt, installed extension file roster and bytes, and supporting assets before it opens the browser listener. The initial renderer build is deferred to that phase to avoid building it before a rejected activation.

The focused fixture reproduced that the root Sourcing WGPU request omitted the strict boot selection. After the repair it checks Sourcing, Generation3D and Puzzle3d routing, tests stale input before and during preparation, and rejects an activation mismatch before serving. Independent SQLite evaluated the fixture ordering. The three focused Bun files passed 10 tests and 88 assertions. No mounted WGPU verdict has been obtained from this change.
