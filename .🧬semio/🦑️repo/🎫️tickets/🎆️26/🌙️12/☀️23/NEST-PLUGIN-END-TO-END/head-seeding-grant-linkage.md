# Head seeding grant linkage

Frozen 512e1f descriptor failed because head seeding referenced `semio_framework_value::retained_clone_grant_admits` at the value root. The canonical public path is `semio_framework_value::retained_clone::retained_clone_grant_admits`, already used by the adjacent head-seeding calls. The single call now uses that path. The original implementation continues to require one item and sufficient copy, capacity, release and depth.

A focused source check verified all four calls use the public path and traced the re-export from the value package through the retained-clone and control contracts to the physical predicate. The new current-snapshot methods and their test callers have matching argument counts; the snapshot slot, authority method and charge method have compatible source signatures. No other production callers were found under OS modules. This is source-level validation; the official build remains the compile proof.
