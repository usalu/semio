# glTF point and line alpha

The glTF renderer gives authored point and line primitives a stroke material from worldStrokeMaterial. That material ignored MASK alpha and cutoff and kept depth writes enabled for BLEND. Masked strokes below cutoff remained visible; blended strokes could incorrectly occlude later geometry. This is separate from texture custody.

Four neutral point/line cases failed against materials independently created by Three.js GLTFLoader. The stroke material now uses the same opaque, mask and blend alpha rules as the existing triangle material. The regression exercises the actual buildMeshVisuals appearance path and compares opacity, cutoff, transparency and depth writes to the loader.

Validation: repo tools exec --light bun -- test on stroke-alpha.test.ts and the adjacent gltf-material test: 20 passed, 35 assertions. No release browser or heavy build was run.
