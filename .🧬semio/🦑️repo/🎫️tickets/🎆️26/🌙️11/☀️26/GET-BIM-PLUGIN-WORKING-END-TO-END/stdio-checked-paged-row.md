# Checked IFC4 Paged Row Construction

Private delta `house-ifc4-checked-paged-row-construction-delta` manifest `a3074ba4cac3d50e4fd5ca9e47b05761f2bd928d3aa00de099e93e407d9e5833` replaces the unchecked row constructor with an infallible simple constructor and a complex constructor accepting two or more components. It returns rejected paged components to the caller, including empty and singleton groups. The SQL complex owner restores rejected pages to its retained slot; simple SQL paths use the simple constructor. The model fixture checks empty and singleton rejection and confirms the singleton payload remains available.

The existing private SQL payload fixture in `house-ifc4-sqlite-complex-indexed-replay-delta` asserts denied transfer, successful retry and eventual controlled retirement. Its combination with this candidate is uncompiled and unrun. Source predecessor hashes are in the delta manifest. No Cargo or live source writes.
