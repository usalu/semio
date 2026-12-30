# Mixed texture coordinates and point/line emission

The live scene material projects the effective KHR_texture_transform texCoord override into each slot. A mixed base-color, metallic-roughness and normal map fixture shares one image but uses different UV sets, rotations, scales and offsets. The actual buildMeshVisuals materials matched independently parsed Three.js GLTFLoader UV channels and transformed coordinate matrices (17 assertions). This tests the renderer and the expected producer projection; it does not execute the native scene producer.

Separately, point and line materials without normals were missing the constant emissive contribution. Khronos specifies the base color multiplied by vertex color plus emissive for these primitives. The renderer now adds constant emissive after vertex-color multiplication using the real Three.js basic/points shader hook, including emissiveStrength and excluding KHR_materials_unlit. It does not approximate an emissive texture as a constant; texture-backed stroke maps remain a separate unsupported path. The exploratory size difference with GLTFLoader was not changed: the specification leaves point size and style undefined.

The neutral fixture failed before the change. The test exercises the actual appearance builder and Three.js shader templates, uses Three.js Color arithmetic as an independent oracle, and checks the unlit exclusion. Focused stroke alpha, emission, mixed-transform and extension texture tests: 15 passed, 71 assertions. No GPU/browser render or native build was run.

Sources: https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html and https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Khronos/KHR_materials_unlit
