# Rig skin linkage

The live named-binding audit 20261230T154223089Z-34674-owux2m found stage imports missing from the influence module. The live binder accepted only four influences while the stage and GPU skinning require all sets. Restored the shared influence table, per-vertex normalization and Three.js-compatible CPU skin transform. Existing JSON fixture and Three.js oracle cover expanded corners, extended sets, transforms and rendering. Focused repo test-file verification was requested; see its result for completion.

Bun transpiler export scan confirmed all three runtime exports. The isolated JSON fixture and Three.js matrix oracle in `rig-linkage.test.ts` passed (1 test, 3 assertions; run 20261230T154708805Z-66951-3c3nha). The two existing focused suites could not load because the unrelated UI host port lacks the `sectionSphere` export (run 20261230T154646145Z-64092-kfh88p). The repo test-file request remains queued under the capacity gate.
