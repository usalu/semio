# Page thumbnail layer budget and layout access

A thumbnail renderer used to encode the first 20,000 paint layers even when later marks remained. A red last layer beyond the limit was reported as a successful white thumbnail in the focused old implementation test. It now checks the first out-of-budget position on a clone of the existing layer iterator before drawing or allocating its raster. The strip already accepts a missing decorative image and retains its row and navigation. The separate user export route still uses its existing paced per-layer raster job.

The thumbnail closure now uses the existing checked page viewport accessor on the surrounding page sheet. Its original implementation cloned all viewports every time the strip needed the closure. The focused 51,128-page model addressed the last and missing page with zero cloned viewports, through both persistent and temporary call shapes.

- Layer boundary failed on the old renderer in `20261228T120626363Z-30488-8hg5t1` and passed five cases on the newly mounted exact function in `20261228T120643623Z-32007-279gha`, including no raster allocations or draw calls above budget. Independent SQLite confirmed the five extent decisions in `20261228T120643697Z-32008-xc9b1a`.
- Old thumbnail closure cloned 51,128 entries in `20261228T120726421Z-35684-zcojpr`. The current owner passed in `20261228T120757114Z-38091-yxxt81`, and the independent SQLite index witness agreed in `20261228T120757114Z-38093-ecwig1`.
- The production long-document suite now directly exercises real raster entry at 20,000 and 20,001 layers. Full managed compilation and browser coverage remain pending.
