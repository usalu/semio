# Detached animated instance lifecycle

The stage only retired deformed meshes with no parent. When a whole instance subtree left the world, its mesh still had the detached instance as parent, so the stage retained the cloned posed geometry and skeleton, marked the removed root as posed, and left moved instance transforms animated until the entire stage was released. Reusing the detached objects outside that stage could therefore show stale animation and retain GPU resources.

A Three.js scene regression reproduced the retained geometry before the fix (11 passed, 1 failed). The stage now reconciles the meshes and roots it actually visited against its own previously posed objects on each relevant draw, releasing absent deformation and restoring absent moved roots. The fixture checks separate retirement of a deformed and moved root, preservation of a still-active root, disposal, reattachment at the same vertex pose, and replacement of a mesh. Existing tests compare the same skinned fixture against Three.js GLTFLoader and AnimationMixer.

Validation: repo tools exec --light bun -- test for the rig stage and pose files: 19 passed, 4,416 assertions. No release browser or heavy build was run.
