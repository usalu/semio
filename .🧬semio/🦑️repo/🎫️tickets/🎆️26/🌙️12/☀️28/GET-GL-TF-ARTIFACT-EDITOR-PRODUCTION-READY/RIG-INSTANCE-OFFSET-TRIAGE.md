# Skinned instance offset regression

The current rig test run reports 29 passed and fails `instance-offset.test.ts:88`: the world-space distance must be less than 0.0001 but was 4.918099321144728 for the first failing vertex. The fixture has an authored instance offset, a transformed parent and skin node, a child mesh translation/rotation, animated joints and morph weights. Three.js GLTFLoader and AnimationMixer supply the oracle.

The expected point at line 86 is `frame · nodeWorld · offset · inverse(nodeWorld) · oracleWorldVertex`; the actual point is `mesh.matrixWorld · mesh.getVertexPosition(...)`. This is an intentional offset-after-deformation assertion, not simply the child mesh local transform.

Probable source cause: stage lines 503–507 apply the authored offset to the instance root, but line 452 sets `bindMatrixInverse = inverse(mesh.matrixWorld) · frame` while bone matrices are glTF-world joint matrices (pose lines 85–87 and stage lines 441–445). Multiplication by `mesh.matrixWorld` at draw/vertex evaluation cancels the entire root and child transform, including the authored offset, leaving `frame · jointWorld · inverseBind · vertex`. The oracle requires the instance offset conjugated through the current node world before that result. The frame and node transformations and arbitrary child mesh transform matter; simply retaining mesh.matrixWorld or inserting the offset in the wrong space is insufficient. Verify both ordinary and extended influence paths and bounds against the same transform when implementing the fix.

This diagnosis is from source and failure output, not a new execution or a proof that no additional regression exists.
