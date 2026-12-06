# Raster Canonical Sealer Frontier

Raster preparation forwards completed items from the sealer checkpoint, so the positive item counters in both stalled publications establish that the sealer exists and has already progressed. The canonical sealer can block when its exact child demand does not fit, when the native receiving control refuses its work quote, or when an admitted native child returns zero physical progress. The current outer log cannot distinguish those three.

The bounded Raster diagnostic now reports the public sealer phase, turn count, completed bytes, native ready and terminal flags, exact preparation demand and next native work quote. A bounded diagnostic at the canonical sealer reports `grant`, `work`, or `child-zero` at the precise refusal, with its grant, demand and work quote. Both use the existing diagnostics switch and power-of-two sampling capped at thirteen records per reason. No budget or behavior changes were made.

A fresh native result is required to identify the actual branch. The marker changes have not been compiled, and no heavy build was run.
