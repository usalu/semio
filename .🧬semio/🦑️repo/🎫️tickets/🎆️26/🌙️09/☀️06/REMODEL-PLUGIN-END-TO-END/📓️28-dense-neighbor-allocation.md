# Allocation-free PatchMatch neighbor stencil

The three callers of `neighbor_offsets` (batch propagation, incremental propagation and speckle traversal) now iterate an ordered stack array. This removes one heap allocation from each use. The left, right, up and down order is kept, preserving tie and traversal order. The return is private to the same module and the three callers use their existing iteration.

The isolated test compiled the exact production function. The previous function allocated once even in the empty one-pixel stencil, which failed the zero-allocation requirement. The replacement passed all nine neutral fixtures with zero observed allocations and exact order against an independent SQLite stencil. Cases cover the interior, four corners, one row, one column, one pixel and a maximum-width/height edge. The native dense module also registers the same fixture for its unit graph. No complete dense crate test or native browser reconstruction timing was run. The active d750 release snapshot predates this edit.

Red run `20261228T164851296Z-26426-izgu5b`. Green run `20261228T164916521Z-27756-pbwg97`.
