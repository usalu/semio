# Crop overlay projection

The active canvas projection previously updated the cropped image and published eight crop cursor zones, but `crop_overlay_records` had no caller. Consequently the frame, handles, dimmed source and localized hint were absent from the projection even when crop state was active. The projection now appends those records using the exact matched scene image asset and current viewport zoom.

The inspector activation and whether pressing `v` exits an already active direct-select crop are separate behavior questions; this change does not establish either. Existing stale mounted visual handling suppresses a live crop preview while the raster is not fresh. A transient mismatch between an older published cursor manifest and the current camera has not been reproduced.

A neutral rotated-frame fixture feeds the native projection regression and an independent Three.js Matrix3 oracle, which passed as run `20270101T150647902Z-93458-yoxxi8`. The pre-change source inspection `20270101T150504972Z-63086-mlrgq7` confirmed the missing producer call; it is not a native red test. The native regression has not been compiled or run because the managed native producer is already admitted. Scoped `repo limits` reported no over/near findings for the production canvas file.
