# Borrowed PSD resource cursor

`PsdResourceCursor` walks one original image-resource record per call, returning the signature, ID and borrowed Pascal-name and payload slices. Header fields and the name are bounded by the format's 255-byte name limit; payload bytes are neither scanned nor copied. It checks the configured count before reading a record, preserves the existing optional final odd payload padding rule, and leaves its position unchanged on error. The ordinary decoder now uses this cursor and retains its previous owned resource copies. This is a prerequisite for funded metadata ingress, not a fully funded decoder.

The neutral fixture has 16 PSD/PSB cases covering empty, multiple, malformed, truncated and limited resources, optional final padding and limit-before-malformed ordering. Python `struct` independently checked all cases (`20261229T194235853Z-35584-2fg3yx`). The actual codec law exercises the borrowed cursor and constructs real PSD/PSB inputs for the decoder; the shared real decoder harness is pending. No editor or layer decoding was changed.

The current native standalone decoder law passed as part of the 15/15 real-compression decoder suite in `20261229T195658529Z-62899-o5jwdi`. The ordinary full Cargo package and mounted Raster integration remain unverified.
