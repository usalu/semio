# 🗄️ Does the image budget protect the 80 MiB archive? No (geometry, 2026-12-24, by reading l2n)

**Rule today** (`📏️image-storage`): base64 size of the images **in the current snapshot** ≤ 73,400,320 (7/8 of 83,886,080); one edit ≤ 66,977,792.
**What the archive holds:** snapshot **and** history (its own comment says removed and undone images stay in history and are not counted).
**One measurement:** a 500×500 import (1,000,000 raw bytes) was stored as 2,050,093 bytes: an image costs about **2 × its raw size**.

| Path | Adds pixels to the archive | Checked before effect | Covered |
| --- | --- | --- | --- |
| first import, paste | snapshot + history | yes | **no**: history not counted |
| second import | same | yes, current images only | **no** |
| delete layer, then import | history keeps the old image (and the removal's inverse) | deleted image counted as free | **no, unbounded** |
| merge, flatten, resize, geometry, layer content, mask from selection, transform selection | new asset each time; old ones stay in history | current images only (transform selection: check not seen) | **no** |
| fill, filter, stroke, gradient, retouch | parameters / points | not needed | yes (by their mutation shape) |
| duplicate layer | no new asset seen | not needed | yes |
| undo, redo | no new copy seen | — | not verified |

**Gap.** Admitted: one photo up to 12.5 MP (50 MB raw → about 100 MB stored); fits only up to about 10 MP. Two 6 MP photos are admitted and do not save. Import/delete cycles pass any current-state limit.

**Options for version 1.** A lower limit on current images of 31,457,280 stored bytes (23.6 MB raw, about 5.9 MP in total; archive about 47 MB, leaving about 36 MB for history) covers normal use, **not** repeated import and delete. A real guarantee needs the history's size in the check (the store would have to report it): next version.
