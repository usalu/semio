# Procedural Document Round-Trip Acceptance

The React journey previously accepted any nonempty download, then checked only for the imported node ID and persisted widget values. That could classify an undrawn or mis-scaled reimport as a pass.

The round-trip row now starts from a fixture-verified Box Shell Preview and passes the actual downloaded file through the browser chooser. It requires the reimport to draw its own imported-geometry triangle mesh and to retain the exported scene's bounds within the authored delivery tolerance. It checks the imported body again after reload, alongside the existing widget and value comparison. The source reference is the whole accepted scene because the default export reads all preview-enabled widgets.

A language-neutral fixture covers a correct body, a stale authored mesh, an empty triangle mesh, a rescaled import and an absent mesh. An independent SQLite check agreed with all five cases. The roster and round-trip tests passed together with 23 assertions, and the mounted probe parsed. The live export, reimport and redraw are still unverified.
