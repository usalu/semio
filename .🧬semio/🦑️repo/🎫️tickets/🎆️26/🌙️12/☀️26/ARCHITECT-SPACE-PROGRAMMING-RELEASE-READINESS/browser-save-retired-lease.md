# Browser save writer-grant fencing

A reproduced retired-writer race allowed an old PUT to continue after its Web Lock was released and a replacement grant was acquired for the same key. The save owner now captures the exact grant returned to that request. After its asynchronous head read it refuses a retired or replaced grant. Once a commit begins, the grant remains pinned until that commit settles, even if the document is released; only then can a successor obtain the lock. Shared `/@browser/os` writes and the no-Web-Locks path keep their existing behavior. This does not claim that a candidate archive is bound to an earlier saved revision.

The schema-backed neutral writer cases and independent SQLite lease-generation oracle pass `20261228T104815098Z-30488-392c22`. The current browser-folder protection tests pass 13/13 in `20261228T104640031Z-8274-rxnyb2`. Real Chromium Web Locks and IndexedDB verify retired-grant refusal, delayed transfer for an in-flight commit, blank and 1,048,577-byte saves, and shared/no-lock paths (`20261228T104738818Z-21665-x64s0c`).

A separate older browser-folder suite (`20261228T104640082Z-8275-8jfxp0`) is incompatible with the current records port: its memory fixture provides `read/catalog` while production requires `head/heads/archive/events`. Those pre-existing fixture failures are outside this change.

The conditional head/archive transaction is not mounted here. Durable Checks still needs authenticated source and root-roster binding, staged holder transfer, crash recovery and reopen custody; see checks-browser-durable-custody.md.
