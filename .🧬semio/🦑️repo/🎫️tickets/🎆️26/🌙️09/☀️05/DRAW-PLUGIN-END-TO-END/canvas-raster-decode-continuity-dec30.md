# Canvas raster decode continuity

The mounted Canvas2d session used to discard an already decoded raster asset as soon as its lane supplied a replacement URL, leaving a blank paint until the replacement decoded. The language-neutral owner/source fixture reproduced this in run 20261230T063250470Z-68745-g01m2w.

The session now holds a decoded asset while a replacement for the same referenced asset and explicit raster owner is pending or has failed. A successful new decode replaces it and releases the old cache entry. A changed or absent owner, an ordinary image URL, a removed asset, and detach never retain the fallback. Rendering verifies the current owner even before its next sync. Existing decode retry and concurrency limits remain in use. Pattern assets follow the same lane.

The focused mounted session suite passed 6/6, 111 assertions (20261230T063427294Z-96020-fh9pes). It exercises a recording canvas and controlled Image decoder, not a real browser image decoder. The existing independent language-neutral raster-lane fixture and new raster-upgrade cases cover the routing expectations; this is not a native producer build or browser acceptance.
