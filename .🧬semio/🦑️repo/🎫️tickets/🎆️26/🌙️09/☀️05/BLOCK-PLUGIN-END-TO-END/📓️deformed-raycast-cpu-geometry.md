# Deformed raycast CPU geometry

The stroke path receives Three.js geometry capable of GPU-only attributes, wider than the Mesh geometry used for the pose-cache key. WeakMap keys and `markWorldDeformed` now use the real stroke geometry type. Before pose sampling or computing bounds, the deformed path refuses positions, morph positions and present skin attributes without a CPU `getX` method. Existing non-deformed stroke handling is unchanged.

The actual Three.js `GLBufferAttribute` regression failed with a CPU `getX` exception in `20261230T071247167Z-65335-sns4r4` and passed along with existing Three.js hit-distance oracle in `20261230T071308999Z-70741-c49idr` (3/3). The real scoped renderer TypeScript check passed `20261230T071407206Z-84711-6slqwu` after the source key type was widened to the actual union of line and point geometry types.
