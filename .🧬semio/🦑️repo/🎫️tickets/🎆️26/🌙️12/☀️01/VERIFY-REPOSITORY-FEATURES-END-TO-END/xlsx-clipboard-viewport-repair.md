# XLSX Clipboard Viewport Repair

The transitional clipboard screenshot showed only worksheet rows 1–4 in the virtualized viewport, so looking up A6 before scrolling could not succeed. The interpreter renders the worksheet in the `table-window-scroll` rowgroup and uses fixed-height indexed rows. The journey now scrolls that viewport to mount destination rows 6–8, returns to rows 2–4 for the source selection, and returns to row 6 for paste. Cell verification also mounts an absent row after reopening. The partial-copy refusal, clipboard text check, complete source selection, destination values, and saved/reopened checks remain in place.

Validation: Bun transpiled the journey successfully with `bun build --target bun --external '*'`. Chromium was not launched for this change; the live browser replay remains required to validate the viewport and clipboard interaction end to end.


The final scroll calculation uses the sticky header's explicit CSS height, which the renderer sets to the same fixed row metric used for spacers and window indexes. Body row heights can grow, so the helper no longer measures a rendered body row. The destination edit checks each row before filling it. A Bun check executed the actual transformed helper, verifying offsets and mount waits for rows 6 and 2. Live Chromium verification is still pending.
