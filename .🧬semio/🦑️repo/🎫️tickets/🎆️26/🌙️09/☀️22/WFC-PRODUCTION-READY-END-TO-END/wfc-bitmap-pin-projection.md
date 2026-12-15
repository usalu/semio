# Bitmap Public Pin Projection Witness

The strict Bitmap journey checks the actual published Canvas2D layer records following the authored History increment. It requires exactly one pin at every coordinate of the 64 by 64 output and compares a stable digest of the complete pin records, including their colors, after reconnect. Existing physical pixel and authored History checks remain mandatory. Explicitly disabling the ticket Canvas witness skips this extra trace-based check.

The focused fixture passed six assertions for complete coverage, missing and duplicate pins, changed color, ordering independence, and malformed input. No browser was started for this change.
