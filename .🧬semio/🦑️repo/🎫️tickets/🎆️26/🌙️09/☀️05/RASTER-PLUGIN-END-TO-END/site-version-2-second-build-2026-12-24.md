# Version 2, second test build: first browser results (2026-12-24, 21:46–21:55)

Component from l2n (freeze 20:50 plus `staged-birth-missing-fields-on-l2n.patch`), type check 805 crates and compile 804 crates, 0 failed. Page: `site-v2r` on port 6187, the old page bundle with the new component. Fresh storage, diagnostics off, images generated in the page.

| Case | Result |
| --- | --- |
| Import 500×500 PNG as first action | works, visible within 45 s at the latest (not timed exactly) |
| Undo, redo, undo, redo | works, no error (redo killed the plugin in the build of 19:10) |
| Reload with the photo visible | photo back between 10 and 20 s |
| Export Document (1,001,699 bytes), Import Document in the same page | works, layer and size complete (trapped before) |
| Import 3000×2000 JPEG (239,173 bytes) | no crash, but still running after 5 minutes |

## Large import: rate

| Time | Completed units |
| ---: | ---: |
| 10 s | 5,504 |
| 32 s | 9,920 |
| 62 s | 12,808 |
| 92 s | 15,296 |
| about 165 s | 21,248 |
| about 225 s | 26,432 |
| about 310 s | 34,112 |

About 200 units per second up to 32 s, then a constant 85 per second. The import blocks publication for photos of normal size. Owner: content.

## Not tested yet

Import Document after wiping storage, pixel comparison, 1000×1000 timing, end of the large import, anything on the real page bundle (6179).
