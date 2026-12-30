# PNG export reuses the prepared paint objects

A PNG draft previously flattened a cached page into a second Vec of cloned JSON layers. This also cloned any image data URLs in those layers. The mounted exporter retains the immutable prepared paint objects through a Send-safe Arc shared with the existing scene cache. It now draws through object and layer indices in their original order, counts empty object advances in the turn budget, and can keep reading its original layers after the cache releases its reference.

The extracted Rust cursor matched independent SQLite ordering in five neutral cases. The tests cover blank and empty-object pages, layers split across turns, original output order, shared pointer identity, and release of the final lease. The previous source lacked the cursor (20261228T095543423Z-79986-7hxbz9). The new cursor passed in 20261228T095621666Z-83260-5z2trl. The existing strict-export regression fixture was updated to use the same prepared object path and still needs the full native check.

The shared lease avoids duplicating layer values. It does not bound scene preparation, a single layer draw, complete raster conversion, PNG compression or final owned retirement on the production route.
