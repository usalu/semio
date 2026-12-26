# The used-up stock is what kills large imports (2026-12-25, 04:45)

Every Source gets 2^31 bytes per currency (capacity, copy, release). It is renewed only below 1/4 and only while no job is outstanding. What one job leaves behind can be too much for a renewal and too little for the next job.

## Test

`profile/series-imports.ts`, one session without a reload, headless browser, package of 6194 (freeze 03:21). The second column differs in one value of the raster bridge: `ORIGINAL_STOCK_LOW_WATER` 4 → 1.15.

| Import | 6194 | 6195 (renew below 87 %) |
| --- | --- | --- |
| 700×700 PNG | 2.3 s | 2.0 s |
| 2300×1800 JPEG | 4.9 s | 7.4 s |
| the same file again | no progress band seen within 25 s, plugin alive | the same |
| 4000×3000 PNG (8.4 MB) | **trap after 10.1 s**: `OwnershipLimit … copy 17/635352302 capacity 1572864/797086` | **done, 18.4 s** |

## Explains

- raster-site's trap on a second large import, and why it is not reproducible every time
- the 12 MP PNG crash of 00:53
- probably the older 3900×3000 crash (not repeated)

## Not covered

One job that spends more than 2^31 by itself; a cancel or cleanup late in a job. One run per column.

## Correction and proper proof (05:03)

The series above could not tell an import from a refusal: it only saw the progress band disappear. The document already held a 4 MP photo, so the 12 MP PNG "done, 18.4 s" was most likely **refused** for size, not imported. The script now also prints the page's notices.

Fresh session, 4000×3000 PNG (8.4 MB) as the first import, then a 700×700 PNG, two tries each:

| Page | 4000×3000 PNG | Then 700×700 PNG |
| --- | --- | --- |
| 6194 (renew below 1/4) | trap after 11.8 s and 10.8 s, capacity 1572864 of 108366 and of 111656 left | not reached |
| 6195 (renew below 87 %) | **imported, scaled to 2364×1773**, 39.2 s and 33.1 s | 3.1 s and 3.4 s |

Noisy 4000×3000 JPEG (5.6 MB), three fresh sessions on 6195: first photo 19.8 to 25.0 s, no trap. A second 12 MP photo in the same document is refused with a clear message ("all images in this document together may take 31,457,280 bytes"), but only after 19 to 22 s, that is after decoding it.

So the renewal does cure the trap. Two large photos in one document are not possible with today's budget.
