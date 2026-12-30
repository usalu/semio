# Compiler stamps import investigation

The live compiler capacity module imports `LANE_STAMPS_TEXTS_V1`, `LANE_STAMPS_V1`, and `pruneLaneStampsV1` from a missing Cargo unit-cache GC stamps module. A scan of the live framework TypeScript and JSON sources found no other definitions or references to those names, and the GC directory has no stamps subtree. No canonical target was found, so no source change was made. Existing GC modules do not expose the missing interface.
