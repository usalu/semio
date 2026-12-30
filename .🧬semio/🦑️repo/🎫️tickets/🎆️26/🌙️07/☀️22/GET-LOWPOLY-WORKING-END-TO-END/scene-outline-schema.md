# Selection outline schema

The Scene lane test imported `🌳️selection-outline/🧬️.json`, which was absent from the live tree and local HEAD. The schema was restored from the existing `CanvasOutlineV1` consumer and authored lane paging vectors: rows, paging bounds and exclusive action or domain-based page routes. A create-only write avoided replacing concurrent work.

The owning `canvas2d-scene-lanes` Bun test passed all 5 tests / 26 assertions in run 20261226T222551028Z-98955-xbkxex, including both valid routes and incomplete, ambiguous or invalid rows. The complete Surface release graph has not been rerun.
