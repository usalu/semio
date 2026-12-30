# Public crop diagnostic

At 04:14 UTC on December 28, Chromium restored the earlier synthetic one-page document with title `Public Pages editor proof` from the published editor. Arming Crop and dragging from (330, 240) to (725, 492) rendered a white rectangular pending preview with a dashed frame and darkened exterior. The same browser state still reported Apply disabled. This establishes that the deployed pointer path populated a pending crop while the controls remained stale.

The synthetic document has one page. Committing `1` in the range field triggered a controls update for the same scope as the empty field. The pending preview stayed visible and Apply became enabled. Applying, saving, and reopening the exact download created a new editor instance that retained crop box `60.203 479.406 455.203 731.406`. Strict pypdf and PyMuPDF independently confirmed those PDF coordinates and the unchanged media box `0 0 612 792`. The output is 1,223 bytes, SHA-256 `e73bd33e5be3e57ded124e8c64fdc631abc00e5ebf8925ae8e28d0954e53eb88`. Repository run `20261228T041412815Z-55955-3ihyho` retains the dual-reader receipt.

This diagnostic characterizes the deployed build and demonstrates the downstream crop/save/reopen route. The existing source fix dirties view controls on pointer tool-state changes. Its browser acceptance must enable Apply directly after the valid drag, with no manufactured range-field refresh, in English and German.

[Crop receipt](🗑️generated/public-crop-0413.json) · [Deployed editor](https://pdf.semio-tech.com/)
