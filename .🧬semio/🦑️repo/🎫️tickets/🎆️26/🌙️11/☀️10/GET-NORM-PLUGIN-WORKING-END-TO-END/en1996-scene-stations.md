# EN 1996 masonry scene

The masonry report and its scene profile now calculate compression resistance at the bottom, middle and top of the wall through the same function. The previous profile applied the slab reduction a second time at the middle station. The stress regression uses a fully supported wall with controlled eccentricity so both the loaded face and the unloading face can be measured.

Native Rust tests passed for station colours, resistance agreement, eccentric stress, every fixture’s structural-scene validation and deterministic projection independent of locale. A separate read-only run matched the regenerated golden scene. Independent JSON inspection found 34 distinct entity IDs, English and German accessible names for every entity, 11 declared layers and a valid layer reference on every entity. The scene contains 15 annotations and 6 legends.

A fresh native build of the masonry catalogue passed all twelve tests, including the case-subject remedy target. The three EN 1991 authored examples also passed in the independent Cargo workspace with the current source.
