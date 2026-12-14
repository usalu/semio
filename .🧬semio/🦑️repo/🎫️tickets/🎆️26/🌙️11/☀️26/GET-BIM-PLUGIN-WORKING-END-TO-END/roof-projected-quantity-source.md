# Roof projected quantity source

The warm IFC quantity is the area of the authored roof footprint after outward overhang offset, falling back to the original footprint when the offset is rejected. It is not the sloped surface area.

IfcOpenShell read both historical captures: the Bay roof product #1959 has projected area 2.268250499 in #4792–4794; the main roof product #1979 has projected area 99 in #4804–4806.

The Bay roof has a curved authored footprint and a 0.1 overhang. Its paid flat-roof outline owns a completed offset ring whose signed-area accumulation uses the exact unflattened bulged edges and applies offset fallback checks. Capture the scalar from that ring before retiring the outline.

The main roof has a supported rectangular gable footprint and a 0.5 overhang. The private donor reconstructs the warm four-edge line offset and miter calculation with fixed arrays, failing closed for unsupported bevels or parallel miters. Capture it from the completed gable underside proof while the source remains live.

Both source donors and their writer borrowers were only checked with rustfmt. Compilation, full paid integration and bitwise output replay remain outstanding.
