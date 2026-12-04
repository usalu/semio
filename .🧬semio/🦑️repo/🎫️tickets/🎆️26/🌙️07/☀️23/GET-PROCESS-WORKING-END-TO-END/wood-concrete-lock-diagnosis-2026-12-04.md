# Wood and Concrete locked graph diagnosis

The held V9 Wood lock and the live lock were byte-identical (SHA-256 `27fdaee0cbec1aee81f3f29246f70f9ad700ba9d0ec3147ff57231b2568d2dfe`); the V9 build failed because that graph needed refreshing. Capacity-managed offline unit-graph probes used private lock copies and left the held tree untouched.

Wood and Concrete both resolved to 829 units with exactly two dependency-edge changes: `semio-framework-mesh-model` no longer directly depends on `semio-framework-value-native-owned`, and `semio-s-artifact-stdio-txt` now depends on `semio-framework-value`. Cargo also canonicalized ordering. There were no package identity or version changes. These are the same manifest edges verified in the prior Robotic repair. Metal resolved to 829 units without changing its lock.

After confirming live input hashes remained unchanged, the resolved copies were installed in the authored Wood and Concrete lockfiles. Their respective SHA-256 values are `955b91224745378b05e484f9ae5dd4a27b5445d237f74f373331f163a9ec36f3` and `28b5150f3dfc145c138b0c91e4ac2795d085e1a157296270da94156d8e7cd122`. Follow-up `--locked --offline` unit-graph checks passed for Wood, Concrete and Metal: each resolved 829 units, exited zero, and left both the private copy and live lock unchanged. These checks used live manifests and are not a substitute for checking the next sealed source.

A successor acceptance run must capture a fresh coherent source digest containing the repaired locks and all current source, verify all five locked unit graphs against that exact held source, then build and publish real artifacts and run the existing verifiers against the same source identity. The old V9 snapshot and its failed results are not reusable as a passing receipt.
